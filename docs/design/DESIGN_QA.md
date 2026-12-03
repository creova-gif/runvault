# DESIGN_QA.md — RunVault

Design v0.1 audit (internal review — NOT user testing; no fabricated
usability results).

## Journey audit

| Journey | Coverage | Gaps |
|---|---|---|
| J1 first brokered call | CLI steps + doctor + live feed receipt | auth/onboarding screens spec-only |
| J2 exfil deny | live feed deny row, receipt detail, simulate | deny-burst alerting UI not drawn |
| J3 audit export | receipts filter + chain proof + verify CTA | export dialog spec-only |
| J4 policy simulate | policy editor + simulate pane | verdict-diff visualization thin |
| J5 scope lifecycle | scope table + revoke confirm copy | expiry-warning surface spec-only |
| J6 offboarding | pricing/billing pane notes | deletion flow not drawn |

## Component state audit

Covered on board 06: button variants, input states, badges, table,
toggle, checkbox, skeleton. Missing artboards: select/menu, dialog,
drawer, tooltip, toast, file upload, pagination, date picker, empty/
error/offline full set — all specced in COMPONENT_INVENTORY.md.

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

- [ ] axe-core clean on /live, /receipts, /policy
- [ ] Keyboard-only J1 + J2 pass
- [ ] All verdict states screenshot-diffed vs Paper
- [ ] Empty/error/offline states implemented, not implied
- [ ] `receipt verify` result rendering verified against real tape
