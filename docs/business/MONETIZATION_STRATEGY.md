# Monetization Strategy

Status: pre-revenue. This is the plan, not a result.

## Phasing

1. **Now (private beta):** free local tier, design partners. Goal is
   workflow evidence — agents actually running through the broker in real
   repos — not revenue.
2. **Phase 3 (Cloud):** usage-metered hosted tier. Bill sandbox runtime
   per vCPU-second and broker throughput per request/GB. The receipt tape
   already produces the metering primitives (per-request bytes, verdicts,
   scopes) — billing is a reporting layer on data we generate anyway.
3. **Enterprise:** annual contract. Sells isolation tier (Firecracker),
   identity (SSO/SAML), deployment control (private CA, upstream root),
   and audit export — the things regulated buyers need that self-hosted
   Community can't provide.

## What we deliberately do not do

- No seat licensing for the core broker (counter-positioning vs.
  seat-based incumbents; also wrong unit for agent workloads).
- No telemetry in Community. Trust is the product; monetizing usage data
  would destroy the moat (`docs/legal/DATA_RIGHTS.md`).
- No artificial lock-in: tape, vault export, and policy are portable
  formats. Switching costs must be earned through accumulated operational
  history, not hostage data.

## Validation gates before building billing

- ≥3 design partners running the broker in a real agent workflow for ≥2
  weeks.
- A Cloud waitlist with stated willingness-to-pay (pricing page already
  captures intent via mailto CTA — instrument it before launch).
- Unit-economics model in `UNIT_ECONOMICS.md` showing positive gross margin
  at projected sandbox density.
