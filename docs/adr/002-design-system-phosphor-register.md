# ADR-002: Design system — phosphor register, instrument-grade console

- **Status:** Accepted
- **Owner:** Justin Mafie
- **Date:** 2026-12-03
- **Deciders:** Design directive (mandatory product design program)

## Context

RunVault needs a standalone identity (explicitly not CREOVA or sibling
ventures) that communicates its actual differentiators: verifiable
egress brokering, adversarial eval corpus, hash-chained receipts. The
product is CLI-first with a planned console; buyers are platform/security
engineers who distrust marketing sheen.

## Decision

- **Mood:** phosphor/terminal register — instrument near-black grounds,
  paper light theme for marketing, single signal-green accent.
- **Type:** Inter (UI) + JetBrains Mono (receipts/code/metadata) +
  IBM Plex Mono (brand wordmark). All OFL.
- **Logo:** original vault mark (shackle + keyhole dot) — conveys
  "credentials at rest, brokered at egress." No mascot: the Vault Keeper
  archetype is expressed through precision, not characters.
- **Verdict contract:** allow/warn/deny/passthrough fixed to
  signal/amber/alert/violet, always icon+label — the receipt motif is the
  brand's signature graphic.
- **Governance:** tokens in `docs/design/`, Paper file as visual source
  of truth, DESIGN.md review gate for new surfaces.

## Alternatives considered

- Generic SaaS gradient/dark-purple direction — rejected: indistinguishable
  from every AI-infra startup; contradicts evidence-first positioning.
- "Rusted" graphite×rust palette — documented as runner-up in the design
  brief; phosphor chosen for instant CLI-native legibility.
- Mascot/companion — rejected: high-stakes security workflows; restraint
  is the brand.

## Consequences

- Dark-first console matches the instrument register; light theme is
  reserved for marketing/docs to keep one intense accent moment.
- Receipt-motif diagrams become the standard explanatory graphic.
- Any rebrand requires updating tokens + Paper file + ADR.
