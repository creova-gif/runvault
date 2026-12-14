# DESIGN_QA.md — RunVault

Design v0.1 audit (internal review — NOT user testing; no fabricated
usability results).

## Journey audit

| Journey | Coverage | Gaps |
|---|---|---|
| J1 first brokered call | CLI steps + doctor + live feed receipt + board 20 onboarding | auth screens drawn v0.2; no user testing |
| J2 exfil deny | live feed deny row, receipt detail, simulate + board 22 deny-burst alert | — |
| J3 audit export | receipts filter + chain proof + board 29 export dialog (JSONL/CSV/signed bundle) | — |
| J4 policy simulate | policy editor + simulate pane | verdict-diff visualization thin |
| J5 scope lifecycle | scope table + revoke confirm + board 29 expiry warning | — |
| J6 offboarding | pricing/billing pane + board 21 + board 29 typed-confirm deletion | — |

## Component state audit

Covered on boards 06, 22, 28: buttons, inputs, badges, table,
toggle, checkbox, skeleton, select/menu, dialog, drawer, tooltip,
toast, file upload, pagination, date range, deny-burst, offline,
empty, permission. Component states are spec-level specimens —
interaction states (hover/focus/disabled per component) remain a
documented contract in COMPONENT_INVENTORY.md, not per-state artboards.

## Accessibility audit (design-level)

- Contrast pairings documented in ACCESSIBILITY.md — needs automated
  verification at implementation (axe-core).
- Verdicts not color-only: enforced by VerdictBadge contract.
- Focus rings specified; keyboard paths defined for feed + ⌘K.
- Live region behavior specified for receipt stream.
- **Not yet done:** real screen-reader pass, 200% zoom test, keyboard-only
  J1/J2 walkthrough — required before release per ACCESSIBILITY.md.

## Consistency check

- One type system, one spacing scale, one verdict contract across all
  boards. CLI specimens match `main.rs` output semantics.
- Honest-status rule applied: phase-2 sandbox surfaces marked "planned";
  no fabricated metrics, logos, or benchmarks anywhere.

## Moat visibility check

- Receipts/chain proof: board 10 — prominent. ✓
- Adversarial corpus: referenced on marketing board 13 + brand docs. ✓
- Policy simulate: board 11. ✓
- Doctor/verification UX: board 11 + CLI board 12. ✓
- Sandbox runtime moat (<100ms rollback): deferred phase 2 — correctly
  absent rather than faked.

## Release checklist (for first console implementation)

- [x] axe-core clean on /live, /receipts, /policy — axe-core 4.14.1
  headless-Chrome pass 2026-12-14: 0 violations on all 14 routes after
  fixes (faint-text contrast tokens, LiveFeed ARIA row roles, Terminal
  scrollable-region focus)
- [x] Keyboard-only J2 web path — verified in real browser 2026-12-14
  (gstack headless Chromium): Tab order nav→method→URL→Simulate,
  Enter submits, INJECT verdict renders with scope. J1 is a CLI
  journey (no web keyboard surface); screen-reader pass still pending
- [ ] All verdict states screenshot-diffed vs Paper — evidence
  screenshots captured (docs/design/qa-evidence/: live.png shows
  PASS/DENY/INJECT rows on real tape, simulate-inject.png, receipts.png);
  formal diff vs Paper artboards still pending
- [x] Empty/error/offline states implemented, not implied — verified in
  code across /live, /receipts, /scopes, /policy, /doctor; /live gained
  an explicit offline-retry indicator 2026-12-14
- [x] `receipt verify` result rendering verified against real tape —
  /receipts/[seq] recomputes entry_hash via lib/verify.ts hashInput,
  contract-tested against the Rust engine (19 vitest cases)
