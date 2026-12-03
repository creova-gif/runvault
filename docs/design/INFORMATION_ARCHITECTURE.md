# INFORMATION_ARCHITECTURE.md — RunVault

## Sitemap

```
runvault.dev (marketing, light theme)
├── /                    product story + hero install
├── /how-it-works        broker pipeline diagram (agent → proxy → upstream)
├── /security            threat model, 30-script corpus, receipts explainer
├── /pricing             Community / Cloud / Enterprise
├── /docs                guides + policy reference
├── /cli                 install + command reference (init, proxy, doctor,
│                        logs, simulate, caps, receipt, vault, demo)
├── /changelog, /blog

app.runvault.dev (console, dark theme) — Cloud plan
├── /live                live egress feed (home)
├── /receipts            searchable tape
│   └── /receipts/:seq   receipt detail + chain proof
├── /policy              scopes.yaml editor + simulate
├── /scopes              vault:// scope management (grant/revoke/expiry)
├── /simulate            dry-run request against policy
├── /doctor              interception self-test
├── /settings            org, agents, members, billing, notifications
```

## Roles

- **Admin** — org settings, scopes, policy, billing.
- **Operator** — live egress, receipts, doctor, simulate.
- **Auditor (read-only)** — receipts, export, chain verify.
- **Agent (machine)** — no UI; consumes `runvault caps` + brokered egress.

## Navigation principles

- Live feed is home — the product's proof is ambient.
- Every list row deep-links to detail; every detail links back to chain.
- ⌘K palette indexes receipts, scopes, and policy sections.
- CLI remains fully functional without the console (open-core truth).
