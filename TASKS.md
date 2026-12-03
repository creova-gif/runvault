# runvault — Execution Checklist

## Wave 1: Day 1–5 Setup
- [ ] Build Rust egress proxy swapping vault://github_ro only when destination matches api.github.com
- [ ] Write 15 security tests proving attacker.com egress is blocked and never sees real tokens
- [ ] Implement OverlayFS copy-on-write snapshot + rollback on Linux VM
- [ ] Expose Python SDK (sandbox.exec, snapshot, rollback)

## Wave 2: MVP & Eval Gate
- [ ] Write ADR-001 in `docs/adr/`
- [ ] Build core deterministic engine + unit/security tests
- [ ] Pass CI checks cleanly
