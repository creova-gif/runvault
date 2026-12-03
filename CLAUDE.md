# CLAUDE.md — RunVault

See `AGENTS.md` for shared engineering standards (all apply here).

## Design governance

Before any UI, brand, marketing, or frontend work:

1. Read `DESIGN.md`, then `BRAND_GUIDELINES.md`, `DESIGN_SYSTEM.md`,
   `UI_UX_STANDARDS.md`, `ACCESSIBILITY.md`.
2. Visual source of truth: Paper file "RunVault — Brand, Design System &
   Product" (`01M8Z2PQAJN0DMEE8DRDV9995F`); see
   `docs/design/PAPER_DESIGN_REFERENCE.md` for the artboard index.
3. Tokens: `docs/design/tokens.json` / `tokens.css` — no raw hex in
   components.
4. New screens need a `SCREEN_INVENTORY.md` row + Paper artboard first.
5. Verdicts are icon + label + color, never color alone.
6. Phase-2 (sandbox runtime) surfaces must be marked "planned", never
   shown as shipped.
