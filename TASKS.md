# runvault — Execution Checklist

## Wave 1: Day 1–5 Setup
- [x] Build Rust egress proxy swapping vault://github_ro only when destination matches api.github.com
- [x] Write 15 security tests proving attacker.com egress is blocked and never sees real tokens (30-vector corpus @100%)
- [x] Implement OverlayFS copy-on-write snapshot + rollback on Linux VM (phase-2a: `runvault-runtime` crate, ADR-003; process/VM isolation still pending — see phase-2b)
- [x] Expose Python SDK (sandbox.exec, snapshot, rollback) — `sdk/runvault.py`

## Wave 2: MVP & Eval Gate
- [x] Write ADR-001 in `docs/adr/`
- [x] Build core deterministic engine + unit/security tests
- [x] Pass CI checks cleanly

## Phase-2 (isolation tiers & egress hardening) — shipped
- [x] Namespace isolation option for `sandbox exec` (`--isolate`: user+mount+pid ns)
- [x] Wire sandbox egress through `runvault proxy` (`exec --egress` injects HTTPS_PROXY/SSL_CERT_FILE)
- [x] `sandbox gc` for discarded uppers
- [x] Measure snapshot/rollback latency on Linux CI (sandbox_bench + start-latency bench; recorded in COMPETITIVE_BENCHMARKS.md)
- [x] gVisor runtime tier implemented (`exec_gvisor` OCI bundle over merged overlay; ADR-004 tier 2)
- [x] gVisor tier verified on Linux CI with real `runsc` (smoke job: OCI exec + overlay-upper write persistence)
- [x] Rootfs images (phase-2c v1): `sandbox create --rootfs <dir|tarball|https-url>` seeds `lower/`; gVisor skips host bind-mounts when a real rootfs is present; CI smoke covers busybox rootfs via dir + tarball + URL
- [x] Network namespace + veth for exec isolation (`exec --netns`: per-exec netns, veth pair, no NAT/default route → fail-closed egress; proxy env points at gateway; CI smoke verifies zero default routes)
- [x] netns composes with gVisor tier (`exec --netns --runtime gvisor`: runsc --network=host inside the veth netns; container's only interface is veth_s with no default route; CI smoke asserts gateway-routable + no external route)
- [x] MicroVM decision — ADR-004: namespaces default, gVisor tier, Firecracker deferred to hosted SKU
