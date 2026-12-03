# DESIGN_SYSTEM.md — RunVault

Implementation-ready component and token spec. Machine-readable source:
`docs/design/tokens.json` + `docs/design/tokens.css`. Visual reference:
Paper file "RunVault — Brand, Design System & Product" (see
`docs/design/PAPER_DESIGN_REFERENCE.md`).

## Token layers

- **Primitive:** ink scale (950–50), paper grounds, signal/amber/alert/
  cyan/violet accents.
- **Semantic:** bg, surface, surface-2, border, border-strong, text,
  text-muted, text-faint, accent, success, warning, danger, info,
  passthrough. Dark theme is default for the console; light (paper)
  grounds for marketing/docs.
- **Component:** receipt-row, badge-verdict, scope-chip, doctor-check,
  terminal-block — composed from primitives in `COMPONENT_INVENTORY.md`.

## Foundations

- **Spacing:** 4px base; scale 4/8/12/16/20/24/32/40/48/64/80/96.
- **Radius:** sm 4, md 6, lg 10, xl 16, full. Cards/panels = lg; buttons
  and inputs = md; badges = full.
- **Borders:** 1px hairlines do all separation. `border` default,
  `border-strong` for emphasis. No shadows except overlays/dialogs
  (single soft shadow token to be added when first overlay ships).
- **Breakpoints:** sm 640 / md 768 / lg 1024 / xl 1280; app container
  1440px, prose 720px.
- **Motion:** 120ms (row insert) / 200ms (state change) ease-out
  `cubic-bezier(0.2,0,0,1)`; `prefers-reduced-motion` → instant.

## Components (summary — full inventory in docs/design/)

Buttons (primary=signal on ink, secondary=surface-2 + border-strong,
destructive=alert text), icon buttons, inputs (default/focus=signal
ring/error=alert ring), textareas, selects, search + ⌘K palette,
checkbox/toggle, tabs, sidebar nav, breadcrumbs, tooltips, dialogs,
drawers, cards, tables/data grids, filters, pagination, badges
(verdict set), toasts, progress, file upload, empty/error/skeleton states.
Domain components: **ReceiptRow** (seq/verdict/request/scope/time, mono),
**ScopeChip** (`vault://name`), **DoctorCheck** (PASS/FAIL rows),
**TerminalBlock**, **PolicyEditor** (YAML + simulate), **ChainProof**
(hash-chain visualization).

Every interactive component ships: default, hover, active, focus-visible,
selected, disabled, loading, success, warning, error — plus empty state
where data-driven.

## Verdict color contract

| Verdict | Token | Usage |
|---|---|---|
| allow | signal #3DDC84 | injected/brokered request succeeded |
| warn | amber #FFB224 | allowed but flagged (scrub, near-expiry) |
| deny | alert #FF6B6B | blocked by policy |
| passthrough | violet #B79CFF | no vault:// refs, receipted optionally |
| info | cyan #5AC8FA | system/diagnostic |

Always rendered as colored dot/dot+label+text — never color alone.
