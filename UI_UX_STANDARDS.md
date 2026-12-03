# UI_UX_STANDARDS.md — RunVault

## Product surfaces

1. **CLI (`runvault`)** — primary phase-1 surface. stdout = results,
   stderr = diagnostics. Exit codes: 0 ok, 1 config/policy error,
   2 vault locked. Color only on TTY. Errors always include remediation.
   Progress is reported as receipt-style lines, not spinners.
2. **Console (app.runvault.dev)** — dark theme, sidebar nav:
   Live egress / Receipts / Policy / Vault scopes / Simulate / Doctor /
   Settings. ⌘K palette for receipts, scopes, policy jumps.
3. **Marketing site (runvault.dev)** — light paper theme; same type
   system; mono used for commands, receipts, and technical claims.

## Interaction rules

- Minimize clicks: the live feed is the home screen; receipt detail is one
  click from any row; simulate is reachable from policy editor and ⌘K.
- Destructive actions (revoke scope, delete vault key) require confirm
  dialog naming the exact scope.
- Revocation semantics are surfaced honestly: in-flight requests complete,
  new requests deny immediately (bounded exposure = one request).
- Agents that bypass proxy env vars are a documented limitation —
  `doctor` surfaces it; UI never implies coverage it doesn't have.

## State coverage (required per component)

Default, hover, active, focus-visible, selected, disabled, loading,
success, warning, error — plus empty/offline/permission states for
data surfaces. Skeletons for tables/lists; never spinners for <300ms ops.

## Content rules

- Commands, flags, `vault://` URIs, hashes, seq numbers → JetBrains Mono.
- Counts, timestamps, metrics → tabular numerals.
- Labels ≥12px uppercase tracked only for section eyebrows.
- Copy follows BRAND_GUIDELINES.md tone: exact, evidence-led, no hype.

## Responsive

Console targets ≥1024px (tablet gets stacked panes, feed stays primary).
Marketing must reflow cleanly at 390px. Touch targets ≥44px on mobile,
≥24px desktop.
