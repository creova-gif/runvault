# RunVault: Ephemeral Sandboxes & Credential Brokering for Agent-First Infra

- **Model:** Open-Core Agent Infra + Serverless Sandbox Cloud (per vCPU-sec + $199/mo) — dual-track: proprietary now, open-core split planned (`docs/legal/IP_AND_LICENSING.md`)
- **YC RFS Alignment:** #12 Agent-First Infrastructure, #66 Agent Infrastructure
- **Google Doc:** [RunVault: Ephemeral Sandboxes & Credential Brokering for Agent-First Infra](https://docs.google.com/document/d/1ec4JNYDE4UuJJSVi6iHXjJXLth6DF0lwYXtYHGQUO24/edit?usp=drivesdk)

## Goal
Sub-200ms ephemeral Linux sandboxes with OverlayFS snapshot/rollback and a zero-secret outbound egress credential proxy for AI agents.

## Evaluation & Acceptance Thresholds
Cold-start < 200ms (warm < 50ms); 100% secret-exfiltration block rate across 30 adversarial scripts; 100% rollback integrity.

## Day 1–5 Quickstart — all shipped
- [x] Build Rust egress proxy swapping vault://github_ro only when destination matches api.github.com
- [x] Write 15 security tests proving attacker.com egress is blocked and never sees real tokens (30-vector corpus @100%)
- [x] Implement OverlayFS copy-on-write snapshot + rollback on Linux VM (plus gVisor tier + fail-closed netns egress — see `docs/adr/004-sandbox-isolation-runtime.md`)
- [x] Expose Python SDK (sandbox.exec, snapshot, rollback)

> Historical spec document — kept for provenance. Current status lives in
> `README.md`, `TASKS.md`, and `docs/strategy/moat-register.yaml`.
