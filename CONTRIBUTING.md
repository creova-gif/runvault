# Contributing

Rust workspace: `crates/runvault-engine` (library) + `crates/runvault-cli`
(binary). Shared standards are in [`AGENTS.md`](AGENTS.md).

## Checks (must pass before merge)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo audit
```

## Rules that matter here

- Every PR identifies the customer value, moat contribution (see
  `docs/strategy/moat-register.yaml`), verification evidence, and security
  impact — per the moat-driven engineering directive in `AGENTS.md`.
- Never commit secrets, `.env` files, or real credentials. Test fixtures use
  obviously-fake values (`rv_test_*`, `bench-secret-not-real`).
- No `.unwrap()`/`.expect()` in production paths; tests may use them.
- Security-corpus changes must keep `exfil_corpus.rs` at 30/30 blocked —
  adding a vector means adding a corpus entry, not just a unit test.
- Record non-trivial design choices in `docs/adr/` (template:
  `docs/adr/000-template.md`).
