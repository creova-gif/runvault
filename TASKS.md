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

## Phase-2b (next)
- [x] Namespace isolation option for `sandbox exec` (`--isolate`: user+mount+pid ns)
- [x] Wire sandbox egress through `runvault proxy` (`exec --egress` injects HTTPS_PROXY/SSL_CERT_FILE)
- [x] `sandbox gc` for discarded uppers
- [ ] Measure snapshot/rollback latency on Linux (`unshare -rm cargo run -p runvault-runtime --release --example sandbox_bench`) and record in COMPETITIVE_BENCHMARKS.md
- [ ] Network namespace + veth for exec isolation (deferred: needs ADR-004, bare --net severs egress)
- [ ] MicroVM decision (Firecracker vs gVisor vs namespaces) — ADR-004, gates cold-start <200ms claim
