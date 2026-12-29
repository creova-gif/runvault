#!/usr/bin/env bash
# ci-docker.sh — run the CI jobs in local Docker (Linux VM).
#
# Substitute for GitHub Actions while Actions billing is blocked, and a
# fast local verify loop generally. Mirrors .github/workflows/ci.yml —
# keep the step lists in sync. Docker Desktop's Linux VM means
# --privileged containers get real root: overlayfs, userns, netns, and
# runsc all work exactly as on the GH ubuntu runners.
#
# Usage: ./scripts/ci-docker.sh [rust|gvisor|web ...]   (default: all)
#
# State lives in named volumes (cargo registry, target dir, node_modules)
# so rebuilds are incremental; the host's target/ and web/node_modules
# are never touched by the Linux builds.

set -euo pipefail
cd "$(dirname "$0")/.."
REPO_ROOT="$PWD"

RUST_IMG="${RUST_IMAGE:-rust:1-bookworm}"
NODE_IMG="${NODE_IMAGE:-node:24-bookworm}"
# Pin the image platform to the host arch — once a second arch variant is
# pulled, an unqualified tag can resolve to the wrong one.
case "$(uname -m)" in
  arm64|aarch64) DOCKER_ARCH=arm64 ;;
  x86_64|amd64)  DOCKER_ARCH=amd64 ;;
  *)             DOCKER_ARCH="$(uname -m)" ;;
esac
PLATFORM="linux/${DOCKER_ARCH}"
CARGO_VOL="runvault-ci-cargo"
TARGET_VOL="runvault-ci-target"
STATE_VOL="runvault-ci-state"
NPM_VOL="runvault-ci-npm"
NEXT_VOL="runvault-ci-next"

JOBS=("$@")
if [ "${#JOBS[@]}" -eq 0 ]; then
  JOBS=(rust gvisor web)
fi

BASE_RUN=(docker run --rm -i --platform "$PLATFORM" -v "$REPO_ROOT:/src" -w /src
  -v "$CARGO_VOL:/usr/local/cargo"
  -e CARGO_TERM_COLOR=always
  -e CARGO_HOME=/usr/local/cargo)

run_rust_job() {
  "${BASE_RUN[@]}" \
    -v "$TARGET_VOL:/cargo-target" \
    -v "$STATE_VOL:/state" \
    -e CARGO_TARGET_DIR=/cargo-target \
    -e HOME=/state -e TMPDIR=/state/tmp \
    --privileged "$RUST_IMG" bash -s <<'EOS'
set -e
mkdir -p /state/tmp
rustup component add rustfmt clippy
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p runvault-runtime --test overlayfs
cargo run -p runvault-runtime --release --example sandbox_bench
cargo run -p runvault-runtime --release --example start_bench
cargo build -p runvault
cargo run -p runvault-engine --example contract_dump -- --check tests/contract/expected.json

apt-get update -qq && apt-get install -y -qq iproute2

BIN=/cargo-target/debug/runvault

set -e
ID=$("$BIN" sandbox create --label netns)
"$BIN" sandbox exec --netns --egress "$ID" -- sh -c "echo proxy=\$HTTPS_PROXY"
"$BIN" sandbox exec --netns "$ID" -- sh -c "ip -o addr show | grep -c 10.77.0.2"
NDEF=$("$BIN" sandbox exec --netns "$ID" -- sh -c "ip route | grep -c default" || true)
[ "$NDEF" = "0" ] || { echo "FAIL: default route present in netns"; exit 1; }
echo "netns smoke OK"

cargo install cargo-audit --locked
cargo audit
EOS
}

run_gvisor_job() {
  "${BASE_RUN[@]}" \
    -v "$TARGET_VOL:/cargo-target" \
    -v "$STATE_VOL:/state" \
    -e CARGO_TARGET_DIR=/cargo-target \
    -e HOME=/state -e TMPDIR=/state/tmp \
    --privileged --cgroupns=host "$RUST_IMG" bash -s <<'EOS'
set -e
mkdir -p /state/tmp
ARCH=$(uname -m)
URL=https://storage.googleapis.com/gvisor/releases/release/latest/${ARCH}
curl -fsSL -o /tmp/gvisor.tar.bz2 ${URL}/gvisor.tar.bz2
curl -fsSL -o /tmp/gvisor.tar.bz2.sha512 ${URL}/gvisor.tar.bz2.sha512
cd /tmp && sha512sum -c gvisor.tar.bz2.sha512
tar -xjf /tmp/gvisor.tar.bz2 -C /usr/local/bin
runsc --version

cd /src
cargo build -p runvault
BIN=/cargo-target/debug/runvault

apt-get update -qq && apt-get install -y -qq busybox-static python3 time iproute2
mkdir -p /tmp/rv-rootfs/bin /tmp/rv-rootfs/etc
BB=$(ls /bin/busybox* /usr/bin/busybox* 2>/dev/null | head -1)
cp "$BB" /tmp/rv-rootfs/bin/busybox
chmod 755 /tmp/rv-rootfs/bin/busybox
ln -sf busybox /tmp/rv-rootfs/bin/sh
ln -sf busybox /tmp/rv-rootfs/bin/cat
tar -cf /tmp/rv-rootfs.tar -C /tmp/rv-rootfs .

set -e
export HOME=/state
mkdir -p /state
ID=$("$BIN" sandbox create --label gvtest)
echo "sandbox: $ID"
"$BIN" sandbox exec --runtime gvisor "$ID" -- /bin/echo hello-from-gvisor
"$BIN" sandbox exec --runtime gvisor "$ID" -- /bin/sh -c "echo persisted > /f.txt"
"$BIN" sandbox exec "$ID" -- cat f.txt
echo "--- gvisor exec latency (informational) ---"
for i in 1 2 3 4 5; do
  /usr/bin/time -f "gvisor exec /bin/true: %e s" \
    "$BIN" sandbox exec --runtime gvisor "$ID" -- /bin/true
done

echo "--- rootfs image smoke (dir + tarball) ---"
RID=$("$BIN" sandbox create --label rvfs --rootfs /tmp/rv-rootfs)
"$BIN" sandbox exec --runtime gvisor "$RID" -- /bin/sh -c "echo rootfs-ok > /r.txt && cat /r.txt"
"$BIN" sandbox exec "$RID" -- cat r.txt
TID=$("$BIN" sandbox create --label rvtar --rootfs /tmp/rv-rootfs.tar)
"$BIN" sandbox exec --runtime gvisor "$TID" -- /bin/sh -c "echo tar-ok > /t.txt"
"$BIN" sandbox exec "$TID" -- cat t.txt

echo "--- rootfs URL smoke ---"
(cd /tmp && python3 -m http.server 8899 >/dev/null 2>&1 & echo $! > /tmp/http8899.pid)
sleep 1
UID2=$("$BIN" sandbox create --label rvurl --rootfs http://127.0.0.1:8899/rv-rootfs.tar)
"$BIN" sandbox exec --runtime gvisor "$UID2" -- /bin/sh -c "echo url-ok > /u.txt"
"$BIN" sandbox exec "$UID2" -- cat u.txt
kill "$(cat /tmp/http8899.pid)" 2>/dev/null || true

echo "--- netns + gvisor smoke ---"
"$BIN" sandbox exec --netns --runtime gvisor --egress "$ID" -- \
  /bin/sh -c "echo proxy=\$HTTPS_PROXY" | grep -q "proxy=http://10.77.0.1:8787"
set +e
"$BIN" sandbox exec --netns --runtime gvisor --egress "$ID" -- \
  /bin/bash -c "echo > /dev/tcp/10.77.0.1/9" 2>/tmp/nerr
# refused = port closed; timed out = iptables DROP filtered it. Both prove
# the veth route to the gateway exists (unlike "unreachable").
grep -qiE "refused|timed out" /tmp/nerr || { echo "gateway not routable:"; cat /tmp/nerr; exit 1; }
"$BIN" sandbox exec --netns --runtime gvisor --egress "$ID" -- \
  /bin/bash -c "echo > /dev/tcp/1.1.1.1/9" 2>/tmp/xerr
grep -qi "unreachable" /tmp/xerr || { echo "external route leaked:"; cat /tmp/xerr; exit 1; }
set -e
echo "netns+gvisor smoke OK"
EOS
}

run_web_job() {
  docker run --rm -i --platform "$PLATFORM" \
    -v "$REPO_ROOT:/src" -w /src/web \
    -v "$NPM_VOL:/src/web/node_modules" \
    -v "$NEXT_VOL:/src/web/.next" \
    "$NODE_IMG" bash -s <<'EOS'
set -e
npm ci
npm test
npm run build
EOS
}

FAILED=()
for job in "${JOBS[@]}"; do
  echo "=== ci-docker: $job ==="
  if "run_${job}_job"; then
    echo "=== $job: PASS ==="
  else
    echo "=== $job: FAIL ==="
    FAILED+=("$job")
  fi
done

if [ "${#FAILED[@]}" -gt 0 ]; then
  echo "FAILED jobs: ${FAILED[*]}"
  exit 1
fi
echo "All jobs passed."
