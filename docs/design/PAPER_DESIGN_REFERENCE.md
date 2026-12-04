# PAPER_DESIGN_REFERENCE.md — RunVault

- **File:** "RunVault — Brand, Design System & Product"
- **URL:** https://app.paper.design/file/01M8Z2PQAJN0DMEE8DRDV9995F
- **Created:** 2026-12 (design v0.1); pages + boards 17–26 added v0.2
- **Pages:** `00 — Cover & Index` (p-1-0) · `01 — Brand & Foundations`
  (p-2-0) · `02 — System & UX` (p-3-0) · `03 — Product Surfaces`
  (p-4-0) · `04 — Growth & Handoff` (p-5-0)
- **Tokens:** 78 design tokens created in-file (colors, fonts, sizes,
  spacing, radius, opacity, containers, breakpoints) mirroring
  `docs/design/tokens.json` / `tokens.css`.

## Artboard index

| # | Artboard | Contents |
|---|---|---|
| 00 | Cover & Index | Brand statement + section index |
| 01 | Brand Strategy | Purpose, positioning, archetype, voice, UVP, audience, taglines |
| 02 | Logo System | Vault mark, lockups, dark variant, construction, clear space, incorrect usage |
| 03 | Color System | Ink/paper neutrals, accents, semantic verdict mapping |
| 04 | Typography | Inter / JetBrains Mono / IBM Plex Mono scale + rules + licenses |
| 05 | Iconography & Graphic Language | 8-icon set, receipt motif, hairline system |
| 06 | Component Library | Buttons, inputs, badges, receipt table, toggle, checkbox, skeleton |
| 07 | Information Architecture | Console/site sitemaps + roles |
| 08 | User Journeys | J1–J3 journey cards |
| 09 | App Shell & Console | Sidebar + topbar + live egress feed |
| 10 | Receipts & Audit | Receipt detail + chain proof panel |
| 11 | Policy, Vault & Doctor | Three-pane trust surface |
| 12 | CLI & Terminal | init/vault/doctor + simulate/logs terminal specimens |
| 13 | Marketing Site | Homepage hero + problem/broker/evidence |
| 14 | Pricing & Billing | 3-tier pricing + billing surfaces note |
| 15 | States, Motion & Accessibility | State/motion/AA rules |
| 16 | Engineering Handoff & QA | Artifacts list + QA checklist + versioning |
| 17 | Brand Applications | Business card, deck cover, OG/social, GitHub banner, email signature |
| 18 | Low-Fi Wireframes | Gray-box /live, /receipts/:seq, /policy layout pass |
| 19 | Responsive Variants | 390 / 768 / 1440 rules for marketing vs console |
| 20 | Auth & Onboarding | SSO-first sign-in, first-run checklist, role matrix |
| 21 | Admin, Billing & Org | Members/roles, usage & billing, security & data |
| 22 | Alerts & Edge States | Deny-burst alert, offline, empty, permission states |
| 23 | Site: Product & How It Works | Marketing nav + 3-step product story + terminal CTA |
| 24 | Site: Security & Trust | Trust-center pillars + honest compliance posture |
| 25 | Site: Docs & Developers | Docs shell, quickstart, CLI/policy/API cards |
| 26 | Site: About, Contact & Legal | Mission, contact channels, legal index |
| 27 | Site: Changelog, Status & Resources | Changelog, status components, resources, use cases |
| 28 | Component Library II: Overlays & Inputs | Select/menu, dialog, drawer, tooltip, toast, upload, pagination, date range |
| 29 | Flow Specimens: Export, Expiry & Deletion | J3 export dialog, J5 scope-expiry warning, J6 typed-confirm org deletion |

## Known gaps (honest register)

- Wireframes are gray-box layout passes, not user-tested.
- Responsive variants are rule-level specimens (390/768/1440), not
  every breakpoint × every screen.
- Brand applications are representative samples, not a full asset kit.
- No AI/agentic surfaces exist yet — phase 1 has no LLM features.
- Logo SVG master exports live in `assets/brand/`; Paper holds vector
  originals.
