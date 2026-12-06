# Competitive Benchmarks — RunVault Phase 1

Measured results only. Methodology and environment noted per entry.
Synthetic/lab results are labeled as such; nothing here is a production claim.

## E6a — broker hot-path microbenchmarks

Command: `cargo run -p runvault-engine --release --example bench`
Environment: Apple Silicon (aarch64-apple-darwin), release build, 100k iters.
Date: 2026-12-03. **Lab/synthetic.**

| Path | Result |
|---|---|
| `SecretScrubber::scrub_str` (64 secrets, ~5.4KB body) | ~406 MiB/s |
| `EgressPolicy::evaluate` (32 scopes, unmatched origin) | ~9.4M evals/sec |

## E6a — end-to-end proxy overhead

Command: `cargo run -p runvault-engine --release --example proxy_bench`
Environment: same host, 300 sequential HTTP/1.1 GETs, ~1KB response body,
local origin, policy-eval + injection + decode + scrub on every request.
Date: 2026-12-03. **Lab/synthetic.**

| Path | p50 | p95 | mean |
|---|---|---|---|
| direct | 1.08ms | 32.79ms | 6.02ms |
| via runvault proxy | 3.71ms | 80.93ms | 15.67ms |
| **median overhead** | **~2.6ms** | — | — |

p95 is noisy (sequential connect-per-request, shared dev machine); median is
the stable signal. MITM (CONNECT+TLS) adds handshake cost on top — not yet
benchmarked end-to-end.

## Security gate — adversarial exfil corpus

`crates/runvault-engine/tests/exfil_corpus.rs`: 30 named vectors
(12 policy origin-confusion + 18 scrub encoding cases) — **30/30 blocked**,
plus live-proxy and live-MITM integration tests covering the real wire path.
Reproduce: `cargo test -p runvault-engine`.

## Not yet measured

- Cold/warm sandbox start times (phase-2 runtime dependency).
- MITM handshake overhead vs direct TLS to same origin.
- Throughput under concurrent connections (proxy is single-threaded
  LocalSet in phase 1 — a known scaling limitation, documented in proxy.rs).

## E6f — sandbox snapshot/rollback latency (OverlayFS, ADR-003)

Command: `cargo run -p runvault-runtime --release --example sandbox_bench`
Environment: GitHub Actions `ubuntu-latest` runner, root,
OverlayFS upper-dir rotation (umount+rename+mount per op), 50 iterations
each, ~1KB writes between ops. Date: 2026-12-04 (CI run 47351929946).
**Lab/synthetic — single shared runner, not production hardware.**

| Op | n | p50 | p95 | max |
|---|---|---|---|---|
| snapshot | 50 | **6.13ms** | 6.54ms | 7.12ms |
| rollback | 50 | **5.85ms** | 7.12ms | 7.90ms |

Rollback <100ms gate: **PASS with ~17x headroom** on this hardware.
Cold/warm *sandbox start* (<200ms/<50ms) still unmeasured — that measures
runtime bring-up (namespaces/gVisor/Firecracker per ADR-004), not FS CoW.

## E6g — sandbox start-path latency (ADR-003/004)

Command: `cargo run -p runvault-runtime --release --example start_bench`
Environment: GitHub Actions `ubuntu-latest`, root, OverlayFS, n=30.
Date: 2026-12-04 (CI run 47352873351). **Lab/synthetic.**

| Path | n | p50 | p95 |
|---|---|---|---|
| cold create (mkdir+mount) | 30 | **1.87ms** | 2.35ms |
| warm exec (spawn+cwd) | 30 | **0.64ms** | 0.89ms |
| warm restore (rollback+exec) | 30 | **6.32ms** | 8.52ms |

Cold-start <200ms gate: **PASS ~100x headroom** (filesystem bring-up only —
runtime/namespace bring-up and rootfs prep not yet included). Warm <50ms:
**PASS**. These measure the `local` namespace tier; gVisor/Firecracker
tiers will have their own start costs (ADR-004).

## E6h — gVisor tier exec latency (ADR-004 tier 2)

Smoke job in `.github/workflows/ci.yml` (`gvisor` job): real `runsc` +
real overlayfs sandbox. Each `sandbox exec --runtime gvisor` is a full
`runsc run` (OCI bundle create → start → wait → delete) against the
sandbox's merged overlay as rootfs.
Environment: GitHub Actions `ubuntu-latest`, root.
Date: 2026-12-06 (CI run 47669524863). **Lab/synthetic — n=5, shared runner.**

| Path | Result |
|---|---|
| gVisor exec `/bin/true` (full container lifecycle) | ~0.08–0.10s per exec |

Notes:
- Writes inside the container land in the sandbox overlay upper
  (`--overlay2=none` disables gVisor's default rootfs tmpfs overlay), so
  snapshot/rollback CoW semantics are preserved across tiers — verified
  by the smoke test (`/f.txt` written under gVisor, read back via local exec).
- ~80–100ms per exec is the *whole* `runsc run` lifecycle, not a warm
  in-container exec; per-exec overhead inside a long-lived sandbox would
  be lower but runsc's model is container-per-exec today.
- Rootfs is the host-userland bind-mount stopgap (ADR-004 phase-2c
  follow-up: real rootfs images).
