# RunVault — Moat Register (narrative)

Machine-readable register: `docs/strategy/moat-register.yaml`.

## Primary moats (phase 1)

1. **Proprietary evaluation corpus (B)** — the 30-script adversarial exfil
   corpus + broker benchmarks are a domain-specific eval suite nobody else
   publishes. Compounds: every bypass found becomes a permanent regression
   test; the corpus itself is a marketing asset ("we test what others don't").
2. **Process power / trust plane (A+E)** — hash-chained receipts + policy
   simulate + doctor make "zero-secret brokering" *independently evaluable*.
   Competitors ship proxies; we ship evidence.
3. **Switching costs via receipts (C)** — accumulated audit tapes are
   customer-specific operational history; `receipt verify` makes the history
   portable and trustworthy (deliberately: portability is the honest version
   of lock-in).

## Phase-2 moat candidates (gated on runtime decision)

- `<100ms` transactional FS rollback — the one perf claim incumbents can't
  match without redesign (E2B snapshots interrupt streams).
- Warm-pool scheduling + cost-aware routing (scale economies).

## Anti-moat notes (honest)

- TLS interception itself is NOT a moat — it's table stakes (Sesame, Infisical
  Agent Vault, Wanaku all do it). Our edge is the eval corpus + receipts +
  the phase-2 rollback substrate.
- Do not claim certifications, benchmarks, or perf numbers not measured.
