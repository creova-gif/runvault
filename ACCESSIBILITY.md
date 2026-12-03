# ACCESSIBILITY.md — RunVault (WCAG 2.2 AA target)

## Requirements

- **Contrast:** ≥4.5:1 body text, ≥3:1 large text and UI components.
  Verified pairings on dark theme: `#F1F4F2` on `#121613` ≈ 15:1;
  `#9AA6A0` on `#121613` ≈ 6.5:1; `#3DDC84` on `#121613` ≈ 9:1;
  `#FF6B6B` on `#121613` ≈ 5.9:1; `#FFB224` on `#121613` ≈ 9.5:1.
  Signal green is never used as text on light grounds below 14px —
  use `#1F6B41` (signal-dim) on paper.
- **Not color-only:** verdicts, status, and chart series always include
  text label or icon shape.
- **Focus:** 2px `--color-accent` ring, 2px offset, on all interactive
  elements; visible on dark and light themes.
- **Keyboard:** full operability — sidebar, tables (row select), ⌘K
  palette, dialogs (focus trap + Esc), live feed (virtualized list
  navigable by arrows).
- **Screen readers:** semantic tables (`<table>` with `<th>`), live
  region (polite) for new receipts — announce verdict + origin, not
  every keystroke; `aria-label` on icon-only buttons.
- **Motion:** `prefers-reduced-motion` disables row-insert animation
  and any live-feed motion.
- **Forms:** labels always visible (no placeholder-only), errors
  identified in text + `aria-describedby`, required marked.
- **Zoom/reflow:** usable at 200% zoom and 390px width; no horizontal
  scroll on marketing pages.
- **CLI:** color is supplementary; PASS/FAIL text always present.

## Testing requirements

Automated: axe-core in e2e for console + site. Manual: keyboard-only
journey through J1 (first brokered call) and J2 (deny path); screen
reader pass on live feed + receipt detail before release. Documented in
`docs/design/DESIGN_QA.md`.
