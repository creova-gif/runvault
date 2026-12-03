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
