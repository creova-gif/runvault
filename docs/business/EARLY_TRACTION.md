# Early Traction Plan

Companion to `GO_TO_MARKET.md` (motion/channels) and
`MONETIZATION_STRATEGY.md` (gates). No invented metrics — every number
below is a target to measure, not a claim.

## Ideal customer profile

- Engineering team (5–50) already running autonomous coding agents
  (Devin, Cursor agents, Codex CLI, custom harnesses) in CI or dev VMs.
- Pain: agents need API credentials (OpenAI/Anthropic/internal APIs) and
  the choices today are "paste secrets into env" or "build per-agent
  credential plumbing."
- Buyer: eng lead or security-conscious founder; evaluator: the engineer
  who owns the agent harness.

## Initial segment

Agent-heavy teams on Linux dev/CI infrastructure — the only segment
where all three isolation tiers work today. macOS-only shops get
broker+console (still useful, narrower pitch).

## Activation funnel (measure these)

1. **Install → init**: `runvault init` + `vault add` completed.
2. **First intercepted call**: one real agent request through
   `runvault proxy` appears on the tape.
3. **First sandbox exec**: `sandbox create` + `exec` with
   `--runtime gvisor` or `--netns`.
4. **Retention**: agent workflow runs through RunVault ≥2 weeks
   (per GO_TO_MARKET success criterion).
5. **Receipt share**: user exports/verifies a tape receipt — the
   hash-chained audit is the trust artifact that sells security review.

## Acquisition channels (ranked)

1. Direct outreach to known agent-heavy teams (private beta, current).
2. Publishable proof: 30-vector exfil corpus + contract-test story —
   security engineering content (blog/Show HN later, post-open-core).
3. Integrations: agent frameworks spawning untrusted code.
4. Docs-as-distribution: `docs/deployment/NOTES.md` quickstart is the
   self-serve path once open-core split ships.

## Pilot program

- 3–5 design partners, 4-week pilots, weekly check-ins.
- Deliverable per partner: real repo, real credentials in vault, receipts
  reviewed by their security lead.
- Exit criteria per partner: ≥1 production agent workflow on RunVault +
  written feedback + (for paid-conversion signal) willingness-to-pay
  interview.

## Metrics to instrument (when control plane exists)

- Weekly active sandboxes, execs/day, verdict mix (allow/warn/deny),
  proxy p50/p95 latency (bench harness exists: `sandbox_bench`,
  `proxy_bench`).
- Until then: manual counts from partner check-ins — do not fabricate.

## Conversion goals

- Beta → design partner: completes pilot exit criteria.
- Design partner → paid (future cloud/enterprise): per
  `MONETIZATION_STRATEGY.md` gates — do not price before ≥3 partners
  show repeated usage.
