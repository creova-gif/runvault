# Pricing & Packaging

Mirrors `web/app/(site)/pricing/page.tsx` — keep them in sync.

## Community — Free (available now, private beta)

- Local broker (Rust binary) + sandbox runtime
- `vault://` scopes, policy engine, hash-chained receipts
- gVisor + namespace isolation tiers
- No account, no telemetry, no secrets leave the machine

## Cloud — Per-vCPU-second (planned, phase 3)

- Hosted broker + sandbox fleet
- Team scopes, members, audit export
- gVisor isolation tier
- Usage-based billing (sandbox runtime per vCPU-sec + broker throughput)

## Enterprise — Contact us (planned)

- Firecracker isolation tier
- SSO/SAML, org policy management
- Private CA + upstream root control
- SLA + dedicated support

## Packaging rules

- Community is free **forever**, not a trial. The moat is adoption +
  accumulated trust, not conversion pressure.
- Cloud pricing is usage-based because the workload is bursty agent
  execution — per-seat punishes exactly the usage pattern we want.
- Enterprise is the only negotiated tier; do not publish a number until
  we have 2+ real deployments to anchor against.
