# BRAND_GUIDELINES.md — RunVault

## Strategy snapshot

- **Purpose:** give every AI agent execution credentials it can use but
  never hold — autonomy without secret sprawl.
- **Positioning:** the zero-secret egress broker and trust plane for
  agent-first infrastructure. Open core, sandbox-agnostic, evidence-first.
- **Archetype:** the Vault Keeper — precise, incorruptible, quietly
  authoritative. A protocol, not a mascot.
- **Audience:** platform engineers and security leads shipping agent
  workloads; DevEx teams at AI infra companies; regulated teams needing
  auditable agent egress.
- **Recommended tagline:** "Zero secrets in the sandbox. Zero doubt in the
  audit." Alternates: "Credentials that never touch the agent." / "Every
  egress, on the record."
- **Moat translation:** competitors ship proxies; RunVault ships evidence —
  a 30-script adversarial corpus, hash-chained receipts, offline chain
  verification, and policy simulation. Brand language must always pair a
  capability claim with its proof mechanism.

## Tone of voice

Plain, exact, evidence-led. Short sentences. No hype adjectives, no "AI-powered"
slop, no unverifiable superlatives. State what is enforced, measured, and
verifiable — and say "planned" for anything unshipped.

- Say "brokered egress," "bound origin," "hash-chained receipt."
- Never say "military-grade," "unhackable," "AI-powered security."
- Numbers only when measured and cited (see moat register).

## Logo system

- **Symbol:** vault mark — rounded body, shackle arc, keyhole dot
  (24×24 grid, 5-unit stroke at 96px, round joins). Exports in
  `assets/brand/`.
- **Wordmark:** `runvault` lowercase, IBM Plex Mono Bold, tight tracking.
- **Lockups:** horizontal (symbol + wordmark) is primary; vertical for
  square formats; symbol-only for favicon/app icon (min 24px).
- **Variants:** mono (single-color for print/emboss), dark (signal green on
  ink), light (ink on paper).
- **Clear space:** keyhole-dot height on all sides. Min sizes: symbol 24px,
  lockup 96px wide.
- **Never:** rotate, recolor parts independently, add gradients/outlines,
  place on busy imagery without a solid backing plate.

## Color

Phosphor register: instrument near-black `#0B0E0C` ground, paper
`#F7F8F6` light ground, signal green `#3DDC84` as the single high-chroma
accent. Semantic pairings are fixed: allow=signal, warn=amber, deny=alert,
info=cyan, passthrough=violet. Full spec in `DESIGN_SYSTEM.md` and
`docs/design/tokens.css`.

## Typography

Inter (UI), JetBrains Mono (code, receipts, metadata, CLI), IBM Plex Mono
(brand wordmark only). Tabular numerals for counts/timestamps. See
`DESIGN_SYSTEM.md` for the scale.

## Applications

Business cards, letterheads, decks, docs, OG images, GitHub banners, and
social assets all use: paper or ink ground, one signal accent moment, mono
metadata, hairline rules. No mascot, no stock photography, no gradient
hero art. Product imagery = real UI screenshots or receipt-motif diagrams.
