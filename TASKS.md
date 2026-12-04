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
- [ ] Process/namespace isolation for `sandbox exec` (unshare/nsjail or microVM)
- [ ] Measure snapshot/rollback latency on Linux (`unshare -rm cargo run -p runvault-runtime --example sandbox_bench`) and record in COMPETITIVE_BENCHMARKS.md
- [ ] Wire sandbox egress through `runvault proxy` automatically
- [ ] `sandbox gc` for discarded uppers
