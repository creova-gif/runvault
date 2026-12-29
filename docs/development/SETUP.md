# Development Setup

## Prerequisites

- Rust stable (rustfmt + clippy components)
- Node.js 24 + npm
- Linux for sandbox tiers (OverlayFS/gVisor/netns); macOS/Windows support
  the broker + console only
- Optional: `iproute2`, `iptables`, `runsc` (gVisor), Docker for
  `scripts/ci-docker.sh`

## Build & run

```bash
# CLI
cargo build -p runvault
cargo run -p runvault -- --help

# Console
cd web && npm ci && npm run dev      # http://localhost:3000
```

First-run flow: `runvault init` creates `~/.runvault` (CA + dirs),
`runvault vault init` + `vault add` seed credentials, `runvault proxy`
starts the broker, then point agents at it via `HTTPS_PROXY` +
`SSL_CERT_FILE=~/.runvault/ca/ca.pem` (see `runvault doctor` for a check).

## Verify

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo audit
cargo run -p runvault-engine --example contract_dump -- --check tests/contract/expected.json
cd web && npm test && npm run build && npm audit
```

Linux-only paths (overlayfs, netns, runsc smokes) cannot run on macOS —
use `scripts/ci-docker.sh [rust|gvisor|web]` for the full privileged
suite in Docker (see script header for details).

## Repo layout

| Path | Contents |
|---|---|
| `crates/runvault-engine` | proxy/policy/vault/tape/scope/secrets/ca |
| `crates/runvault-runtime` | sandbox: overlayfs, gvisor, netns |
| `crates/runvault-cli` | `runvault` binary |
| `web/` | Next.js console + marketing |
| `sdk/` | Python wrapper (`pip install ./sdk`) |
| `tests/contract/` | TS↔Rust policy fixtures |
| `docs/` | adr, strategy, business, legal, design, product |
| `scripts/ci-docker.sh` | local Docker CI substitute |

## Conventions

- Read `AGENTS.md` / `CLAUDE.md` first — moat register, design tokens,
  and contract-fixture rules are mandatory.
- Verdicts render icon + label + color; tokens only, no raw hex.
- No `.unwrap()`/`.expect()` in production Rust paths.
- PRs need the moat checklist (see `.github/PULL_REQUEST_TEMPLATE.md`).
