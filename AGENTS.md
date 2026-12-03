# Shared Engineering Standards (Antigravity, Claude, Devin, GStack)

1. **Architecture & Decisions:** Record every non-trivial design choice in `docs/adr/` using `docs/adr/000-template.md`.
2. **Code Quality & Static Analysis:**
   - **Python:** Python 3.12+, `mypy --strict`, `ruff check`, Pydantic v2. Use `decimal.Decimal` for financial/claims math.
   - **Rust:** `rustfmt`, `cargo clippy -- -D warnings`, `cargo audit`. Never use `.unwrap()` or `.expect()` in production paths.
3. **Testing & Verification:** Every PR must include deterministic unit/security tests. Never claim benchmarks without running them.
4. **Security:** Never commit `.env` files, API keys, or real customer/claimant/candidate PII.

5. **Moat-Driven Engineering (MANDATORY):** Every significant change must
   strengthen a registered moat (`docs/strategy/moat-register.yaml`) or be
   justified as necessary for usability/security/reliability. PRs must state:
   customer value, moat contribution, verification evidence, security
   implications. Never claim benchmarks/certifications/perf numbers that were
   not measured. See `docs/strategy/COMPETITIVE_MOATS.md`.

6. **Design Governance (MANDATORY for UI/brand/frontend work):**
   - Read `DESIGN.md` first; follow `BRAND_GUIDELINES.md`, `DESIGN_SYSTEM.md`,
     `UI_UX_STANDARDS.md`, and `ACCESSIBILITY.md`.
   - Use design tokens from `docs/design/tokens.css` — never raw hex values
     in components.
   - Verdicts (allow/warn/deny/passthrough) must always render icon + label +
     color; never color alone.
   - New screens require a row in `docs/design/SCREEN_INVENTORY.md` and a
     Paper artboard (file `01M8Z2PQAJN0DMEE8DRDV9995F`) before implementation.
   - The CLI surface (`crates/runvault-cli`) is the semantic reference; the
     console visualizes the same tape/policy/vault — never a second source
     of truth.
   - Never depict unimplemented (phase-2) features as operational.
