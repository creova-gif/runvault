# RunVault: Ephemeral Sandboxes & Credential Brokering for Agent-First Infra

- **Model:** Open-Core Agent Infra + Serverless Sandbox Cloud (per vCPU-sec + $199/mo)
- **YC RFS Alignment:** #12 Agent-First Infrastructure, #66 Agent Infrastructure
- **Spec & GTM Doc:** [RunVault: Ephemeral Sandboxes & Credential Brokering for Agent-First Infra](https://docs.google.com/document/d/1ec4JNYDE4UuJJSVi6iHXjJXLth6DF0lwYXtYHGQUO24/edit?usp=drivesdk&ouid=110227624285917376281)
- **Portfolio Strategy:** [00 - Startup & Open-Source Cross-Project Strategy](https://docs.google.com/document/d/12Wpg5mMGnjnl2uhMBTOR0QqRzQj8kwfzTLpvLoRuB5Q/edit?usp=drivesdk&ouid=110227624285917376281)
- **Standards:** See `AGENTS.md`, `PROJECT_SPEC.md`, and `TASKS.md`.

## Status: Phase 1 — broker wedge (implemented)

RunVault today is a **zero-secret egress credential broker**: a local proxy
that injects vault-held credentials into allowlisted origins so agents never
see them, with hash-chained audit receipts. The sandbox/runtime layer is
phase 2 (see `docs/adr/001-broker-first-wedge.md`).

### Quickstart

```bash
cargo install --path crates/runvault-cli   # or: cargo build && target/debug/runvault

runvault init                              # tenant CA -> ~/.runvault/ca
runvault vault init                        # age-encrypted (PQ) credential vault
runvault vault set github_ro --secret ghp_...   # prompts if --secret omitted
cp policy.example.yaml policy.yaml         # edit scopes for your origins
runvault proxy --policy policy.yaml        # listens on 127.0.0.1:8787

export HTTPS_PROXY=http://127.0.0.1:8787
export SSL_CERT_FILE=$HOME/.runvault/ca/ca.pem
runvault doctor                            # verifies interception works
```

Then any agent traffic through the proxy gets credentials injected per
`policy.yaml` scopes; everything is receipted (`runvault logs`,
`runvault receipt verify`).

### Verify

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace     # 32 tests incl. 30-vector exfil corpus @100% block
cargo audit
```

Benchmarks: `cargo run -p runvault-engine --release --example bench` and
`--example proxy_bench` (results in `docs/evaluation/COMPETITIVE_BENCHMARKS.md`).
