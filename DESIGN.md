# DESIGN.md — RunVault design governance

RunVault's product surfaces are designed in Paper (see
`docs/design/PAPER_DESIGN_REFERENCE.md`). This file is the entry point for
anyone touching UI, brand, or frontend code.

## Non-negotiables

1. **Instrument-grade, not startup-generic.** Hairline borders, mono
   metadata, evidence-first layouts. No gradients, glows, decorative 3D, or
   mascot characters.
2. **Verdicts are never color-only.** `allow`/`warn`/`deny`/`passthrough`
   always pair color with icon + text label.
3. **Receipts are the signature.** Any surface showing egress activity uses
   the receipt row pattern (seq · verdict · request · scope · time) in
   JetBrains Mono.
4. **Honest states.** Never depict unimplemented features as operational.
   Phase-2 sandbox surfaces are marked "planned" until shipped.
5. **Tokens only.** No raw hex values in components — use
   `docs/design/tokens.css` variables.

## Documents

| Doc | Covers |
|---|---|
| `BRAND_GUIDELINES.md` | Purpose, voice, logo rules, applications |
| `DESIGN_SYSTEM.md` | Tokens, components, patterns |
| `UI_UX_STANDARDS.md` | Interaction, states, CLI/terminal rules |
| `ACCESSIBILITY.md` | WCAG 2.2 AA requirements |
| `docs/design/*` | IA, journeys, inventories, Paper reference, implementation mapping, QA |

## Design review gate

New features require: journey check (`USER_JOURNEYS.md`), component reuse
check (`COMPONENT_INVENTORY.md`), state coverage (default/hover/focus/
disabled/loading/error/empty), and accessibility pass before implementation.
Record non-trivial design decisions in `docs/adr/`.
