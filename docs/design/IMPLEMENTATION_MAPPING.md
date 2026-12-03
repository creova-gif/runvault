# IMPLEMENTATION_MAPPING.md — RunVault

How Paper designs map onto the repo. The frontend stack is not yet chosen;
when it is, this table is the contract. Tokens land first.

## Design versioning

- Design v0.1 = Paper file `01M8Z2PQAJN0DMEE8DRDV9995F` + `tokens.json`/`tokens.css`.
- Implementation version tracked per row below; discrepancies logged here.

## Screen → route → component map

| Paper board | Route | Components | Impl status |
|---|---|---|---|
| 09 App Shell & Console | `/live` | AppShell, Sidebar, Topbar, LiveFeed, VerdictBadge, ReceiptRow | not started |
| 10 Receipts & Audit | `/receipts`, `/receipts/:seq` | ReceiptTable, ReceiptDetail, ChainProof | not started |
| 11 Policy/Vault/Doctor | `/policy`, `/scopes`, `/simulate`, `/doctor` | PolicyEditor, ScopeTable, DoctorCheck, SimulatePanel | not started |
| 12 CLI & Terminal | `runvault *` | n/a — Rust CLI already implements surface | CLI exists (crates/runvault-cli) |
| 13 Marketing Site | `runvault.dev/*` | MarketingNav, Hero, PipelineDiagram, InstallBlock | not started |
| 14 Pricing & Billing | `/pricing`, `/settings/billing` | PricingCard, BillingPanel | not started |
| 06 Component Library | — | all primitives in COMPONENT_INVENTORY.md | not started |

## CLI parity note

The CLI (`crates/runvault-cli`) is the shipping surface today; its output
format (PASS/FAIL, receipt-style log lines, mono IDs) is the reference the
console must match semantically. Console is a visualization layer over the
same tape/policy/vault — never a second source of truth.

## Token adoption order

1. `tokens.css` variables → global stylesheet / Tailwind theme mapping.
2. Verdict color contract → single `VerdictBadge`/`verdictColor()` util.
3. ReceiptRow → shared component used by live feed, receipts table, and
   any future export preview.
4. Typography → Inter + JetBrains Mono + IBM Plex Mono (brand only) via
   font loader; all three are OFL-licensed.

## Engineering rules for implementers

- No raw hex in components; semantic tokens only.
- Verdicts always icon+label+color (see DESIGN_SYSTEM.md contract).
- `runvault receipt verify` semantics must be representable in UI —
  chain state is data, not decoration.
- New screens require a row in SCREEN_INVENTORY.md + Paper artboard before
  implementation (see DESIGN.md review gate).
