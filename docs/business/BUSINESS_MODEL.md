# Business Model — RunVault

Status: private beta. No revenue yet. This document describes the intended
model; anything not yet shipping is marked **planned**.

## What we sell

RunVault brokers credentials for AI agents: secrets stay in an encrypted
local vault, agents receive scoped `vault://` injection at the egress proxy,
and every decision lands on a hash-chained receipt tape. The wedge is
**zero-secret egress** — agents get capability, never the secret.

## Revenue model (dual-track)

| Tier | Price | Status | What it is |
|---|---|---|---|
| Community | Free | Available (private beta) | Local broker + sandbox runtime. No account, no telemetry. |
| Cloud | Per-vCPU-second + broker throughput | Planned (phase 3) | Hosted broker + sandbox fleet, team scopes, audit export, gVisor tier, usage billing. |
| Enterprise | Contact us | Planned | Firecracker tier, SSO/SAML, org policy, private CA/root control, SLA. |

The Community tier is the adoption engine, not the business. It exists so
developers hit the "agent needs a credential" moment and discover the
broker. Revenue comes from Cloud (usage) and Enterprise (compliance).

## License posture (dual-track, decided 2026-12-12)

- **Now:** proprietary all-rights-reserved (`LICENSE`, © CREOVA). Source is
  shared under private-beta terms only.
- **Planned:** open-core split — the broker engine + CLI + console go
  open source (license TBD at split time); the hosted control plane,
  billing, and fleet management stay proprietary. Rationale: the
  counter-positioning moat — incumbents can't copy local-first/sovereign
  deployment without disrupting their hosted-seat economics — plus
  developer-adoption flywheel. The split requires an IP review first
  (`docs/legal/IP_AND_LICENSING.md`).

Until the split ships, public copy must not claim "open source."
