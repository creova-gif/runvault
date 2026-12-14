# RunVault

Zero-secret egress credential brokering and sandboxed execution for
AI agents. Agents get scoped credentials injected at the proxy — they
never see the secrets — and every decision lands on a hash-chained,
verifiable receipt tape.

**Status:** private beta · **License:** proprietary (all rights reserved)
· dual-track open-core plan documented in `docs/legal/IP_AND_LICENSING.md`

## What it does

- **Credential broker** — local forward proxy + HTTPS CONNECT MITM.
  `vault://` scopes bind credentials to origins; the agent receives
  injected auth, never the secret. Agent-supplied auth headers are denied.
- **Receipt tape** — every allow/inject/deny is appended to a
  hash-chained JSONL log; `runvault receipt verify` detects tampering.
- **Sandbox runtime** — OverlayFS copy-on-write filesystems with O(1)
  snapshot/rollback (~6 ms measured on CI), three isolation tiers:
  `local` namespaces, `gvisor` (real `runsc`, ~80–100 ms/exec), and
  fail-closed `--netns` egress (no route off-host except the proxy
  gateway).
- **Console + marketing site** — `web/` (Next.js): live tape feed,
  receipt chain proof, policy/scope inspection, dry-run simulate,
  doctor checks, and the public-facing pages.

## Quickstart

```bash
cargo install --path crates/runvault-cli   # or: cargo build --release

runvault init                              # tenant CA -> ~/.runvault/ca
runvault vault init                        # age-encrypted (PQ) credential vault
runvault vault set github_ro --secret ghp_...   # prompts if --secret omitted
cp policy.example.yaml policy.yaml         # edit scopes for your origins
runvault proxy --policy policy.yaml        # listens on 127.0.0.1:8787

export HTTPS_PROXY=http://127.0.0.1:8787
export SSL_CERT_FILE=$HOME/.runvault/ca/ca.pem
runvault doctor                            # verifies interception works
```

Sandbox exec with fail-closed egress (Linux, needs root):

```bash
runvault sandbox create --label task --rootfs ./rootfs   # dir, tarball, or https URL
runvault proxy --listen 0.0.0.0:8787 --policy policy.yaml # non-loopback for netns
runvault sandbox exec --netns --egress --runtime gvisor <id> -- your-agent-cmd
```

Python SDK: `sdk/runvault.py` (`Sandbox.create/exec/snapshot/rollback`).

## Repository layout

| Path | Contents |
|---|---|
| `crates/runvault-engine` | Broker core: vault, policy, proxy/MITM, receipts, scrubber |
| `crates/runvault-runtime` | OverlayFS sandbox: snapshots, rollback, gVisor, netns |
| `crates/runvault-cli` | `runvault` binary — init/vault/proxy/doctor/logs/simulate/caps/sandbox |
| `web/` | Next.js console + marketing site |
| `sdk/` | Python SDK |
| `tests/contract/` | Shared TS↔Rust policy/receipt fixtures |
| `docs/` | ADRs, threat model, strategy, evaluation, business, legal |

## Verify

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace     # incl. 30-vector exfil corpus @100% block
cargo audit
cd web && npm ci && npm test && npm run build
```

Benchmarks: `cargo run -p runvault-engine --release --example bench`,
`--example proxy_bench`, and recorded results in
`docs/evaluation/COMPETITIVE_BENCHMARKS.md`.

## Docs

- Threat model: `docs/THREAT_MODEL.md` · ADRs: `docs/adr/`
- Engineering standards: `AGENTS.md` · Security reports: `SECURITY.md`
- Strategy/moat register: `docs/strategy/` · Business model: `docs/business/`
