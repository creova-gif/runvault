# SCREEN_INVENTORY.md — RunVault

Mapped to Paper artboards (file "RunVault — Brand, Design System &
Product") and target routes.

## Console (app.runvault.dev) — dark theme

| Screen | Route | Paper board | Status |
|---|---|---|---|
| Live egress feed | /live | 09 — App Shell & Console | designed |
| Receipt detail + chain proof | /receipts/:seq | 10 — Receipts & Audit | designed |
| Receipts list | /receipts | 06 — Component Library (table) | designed |
| Policy editor + simulate | /policy | 11 — Policy, Vault & Doctor | designed |
| Scope management | /scopes | 11 | designed |
| Simulate | /simulate | 11 | designed |
| Doctor self-test | /doctor | 11 | designed |
| Settings / billing / members | /settings/* | 14 — Pricing & Billing (billing pane) | partial |
| Sign in / sign up / SSO / MFA | /login, /signup | — | spec only (standard auth patterns) |
| Empty states (no receipts, no scopes) | per-route | 15 — States | designed |

## CLI surfaces (designed as terminal specimens)

`runvault init` · `vault init/set/get/list/delete` · `proxy` · `doctor` ·
`logs [--follow]` · `simulate` · `caps` · `demo` · `receipt verify/tail`
— all rendered on board 12 — CLI & Terminal.

## Marketing site (runvault.dev) — light theme

| Page | Route | Paper board | Status |
|---|---|---|---|
| Homepage hero + problem/broker/evidence | `/` | 13 — Marketing Site | implemented |
| How it works (3-step + pipeline + CTA) | `/how-it-works` | 23 | implemented |
| Security & trust posture | `/security` | 24 | implemented |
| Docs quickstart | `/docs` | 25 | implemented |
| CLI command reference | `/cli` | 12 + 25 | implemented |
| Pricing (3 tiers) | `/pricing` | 14 | implemented |
| Changelog | `/changelog` | 27 | implemented |
| About/contact/legal, blog, status page | `/about`, `/blog`, `/status` | 26–27 | deferred |

## Explicitly deferred (do not design as shipped)

Mobile app, desktop app, sandbox runtime UI, Python SDK docs site —
phase 2 per `docs/plans/2026-12-03-runvault-ceo-review.md`.
