# Changelog

All notable changes to RunVault. Format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[SemVer](https://semver.org/).

## [0.1.0] — 2026-12-29

First private-beta release: zero-secret egress credential broker and
ephemeral sandbox runtime for AI agents.

### Added

- **Egress proxy** — HTTP forward proxy + HTTPS CONNECT MITM with a
  per-install age-encrypted CA; agents get credentials injected at the
  broker, never inside the sandbox.
- **Policy engine** — allow/deny rules with scope binding; shared contract
  fixtures (`tests/contract/`) keep the Rust engine and TypeScript console
  in parity (19 vitest cases + `contract_dump --check`).
- **Credential vault** — `runvault vault` stores secrets age-encrypted
  (X25519, PQ-hybrid) under `~/.runvault/vault`.
- **Receipt tape** — append-only hash-chained JSONL audit log;
  `runvault receipt verify` detects tampering.
- **CLI** — `init`, `vault`, `proxy`, `doctor`, `logs`, `simulate`, `caps`,
  `demo`, `sandbox` (create/exec/snapshot/rollback/list).
- **Sandbox runtimes (Linux)** —
  - OverlayFS copy-on-write snapshots/rollback (~6 ms measured);
  - gVisor (`runsc`) OCI exec tier, ~0.1 s/exec;
  - fail-closed network namespaces (veth /30, no default route, proxy-only
    egress) composing with both tiers;
  - rootfs images from directory, tarball, or `https?://` URL.
- **Web console** — Next.js 16 + React 19: live tape, policy, scopes,
  receipts, simulate, doctor, marketing pages. axe-core clean (0
  violations, both themes); offline-aware live feed.
- **Security corpus** — 30-vector exfiltration suite at 100% block plus
  live-proxy integration tests.
- **Python SDK** — `sdk/runvault.py` thin wrapper (create/exec/snapshot/
  rollback).
- **CI** — `.github/workflows/ci.yml` (fmt/clippy/test/audit/contract/
  privileged smokes), `.gitlab-ci.yml` mirror, and
  `scripts/ci-docker.sh` local privileged-container substitute.
- **Release workflow** — `v*` tags build linux/macOS binaries + sha256
  checksums (requires working Actions minutes).

### Fixed

- gVisor exec inside a netns now uses `nsenter --net=` — `ip netns exec`
  enters a fresh mount namespace without `/sys/fs/cgroup`, breaking
  runsc's cgroup setup.
- Console contrast tokens raised to WCAG AA (dark `#7A8680`, light
  `#5F6B64`); ARIA row roles and scrollable-region focus added.

### Known limitations

- Sandbox tiers are Linux-only; macOS/Windows get broker + console.
- No rootfs registry pull — supply a directory, tarball, or URL.
- `sdk/runvault.py` has no pip packaging yet.
- GitHub Actions billing outage at release time: CI evidence produced by
  `scripts/ci-docker.sh` (all jobs green); Actions-based release workflow
  untested.

[0.1.0]: https://github.com/creova-gif/runvault/releases/tag/v0.1.0
