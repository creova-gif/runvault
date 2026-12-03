# COMPONENT_INVENTORY.md — RunVault

Status: ● designed in Paper · ○ spec only · ◌ planned (phase 2)

## Primitives

| Component | States | Notes |
|---|---|---|
| Button | default/hover/active/focus/disabled/loading | primary=signal-on-ink, secondary=surface-2, destructive=alert |
| IconButton | same + tooltip | ≥24px target, aria-label required |
| Input / Textarea | default/focus/error/disabled | mono font for vault:// & URLs; error text + aria-describedby |
| Select / Menu | open/closed/disabled | keyboard nav, typeahead |
| Checkbox / Radio / Toggle | checked/unchecked/indeterminate/disabled | toggle for binary settings (scrub, logging) |
| Tabs / Breadcrumbs / Tooltip / Popover | — | standard ARIA patterns |
| Dialog / Drawer | open/close, focus trap | destructive confirms name the object |
| Card / Table / DataGrid | sort/filter/paginate/empty/loading | real `<table>` semantics |
| Badge | verdict set + neutral + scope-chip | color+label, never color-only |
| Toast / Banner | info/success/warn/error | deny-burst alerts = warn/error |
| Progress / Skeleton / Empty / Error / Offline | — | skeleton for tables; verb-first empty CTA |
| FileUpload | idle/drag/progress/error | policy.yaml drag-in |
| ⌘K CommandPalette | open/filtered/empty | indexes receipts, scopes, routes |

## Domain components (the moat surfaces)

| Component | Purpose |
|---|---|
| ReceiptRow | seq · verdict · method+origin+path · scope · time — mono, verdict-colored rail |
| ReceiptDetail | field table (prev_hash, action, injected, chain) + ChainProof panel |
| ChainProof | hash-chain visualization + offline verify CTA |
| ScopeChip | `vault://name` chip → scope detail link |
| DoctorCheck | PASS/FAIL row + remediation hint |
| PolicyEditor | YAML editor + simulate panel with verdict diff |
| LiveFeed | virtualized receipt stream, live region polite, pause-on-hover |
| VerdictBadge | allow/warn/deny/passthrough/info — dot + label |
| TerminalBlock | CLI output specimen (docs/marketing) |
| ◌ SandboxCard / RollbackTimeline | phase-2, marked "planned" until shipped |

## AI/agentic surfaces

Phase 1 has no LLM features — deliberately. When agent-assist lands:
recommendation vs verified-fact separation, evidence/citation component,
confidence indicator, and human-approval interface are required patterns
(see Paper board 22 spec in `PAPER_DESIGN_REFERENCE.md` gaps).
