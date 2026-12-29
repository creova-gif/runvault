# RunVault — Product Architecture

Verified against the repository on 2026-12-28. This describes what exists,
not what is planned. Plans live in `docs/adr/` and `docs/roadmap/`.

## System shape

RunVault is a **local-first, single-operator** system. There is no hosted
backend, no multi-tenancy, no external database. All state is files under
`~/.runvault/` (vault, CA, policy, tape, sandboxes). The only network
surfaces are:

1. The egress proxy (HTTP forward proxy + HTTPS CONNECT MITM) that agents
   point at via `HTTPS_PROXY`.
2. The Next.js console, which reads the same on-disk state through API
   routes — the CLI remains the semantic source of truth
   (`AGENTS.md` design governance §6).

## Components

| Crate / dir | Role | Key files |
|---|---|---|
| `runvault-engine` | Policy evaluation, MITM proxy, vault (age-encrypted), receipt tape, scope model, secret injection | `proxy.rs` (655), `policy.rs`, `secrets.rs`, `receipts.rs`, `ca.rs`, `vault.rs` |
| `runvault-runtime` | Ephemeral sandboxes: OverlayFS CoW snapshots/rollback; gVisor (`runsc`) exec tier; fail-closed netns egress | `sandbox.rs` (851), `overlay.rs` |
| `runvault-cli` | Single `runvault` binary: init/vault/proxy/doctor/logs/simulate/caps/demo/sandbox/receipt | `main.rs` (624) |
| `web/` | Next.js 16 + React 19 console + marketing pages; token-driven design system | `web/app`, `web/lib` (contract mirror of engine) |
| `sdk/runvault.py` | Thin Python wrapper over the CLI (create/exec/snapshot/rollback) | — |
| `tests/contract/` | Shared fixtures (`cases.json` + `expected.json`) proving TS↔Rust policy parity | `contract_dump --check` in CI |

## Data model (files, not a DB)

- `~/.runvault/vault` — age (PQ) encrypted JSON map `vault_key -> secret`.
- `~/.runvault/ca/` — per-install MITM CA (cert + key); agents trust it via
  `SSL_CERT_FILE`.
- `~/.runvault/policy.*` — allow/deny rules evaluated per request.
- `~/.runvault/tape.jsonl` — append-only, hash-chained receipt tape;
  `runvault receipt verify` detects tampering.
- `~/.runvault/sandboxes/sb-*` — merged/upper/work dirs per sandbox
  (OverlayFS), plus OCI bundles for gVisor exec.

## Isolation tiers (runtime)

1. **OverlayFS CoW** — snapshots/rollback ~6 ms; namespace isolation.
2. **gVisor (`runsc`)** — real OCI container exec; user-supplied rootfs
   (dir, tarball, or `https?://` URL fetched via curl). ~80–100 ms/exec.
3. **Fail-closed netns** — veth /30 (`10.77.0.x`), no default route; only
   the broker proxy is reachable. Composes with gVisor via
   `runsc --network=host` inside the netns.

All sandbox state must live on a filesystem that supports overlayfs
upperdir — i.e. not overlayfs itself (learned in Docker CI: containers
need `HOME`/state on a named volume or tmpfs).

## Contracts & verification

- `tests/contract/cases.json` is the single source of truth for policy
  semantics; `web/lib/contract.test.ts` (19 vitest cases) and
  `cargo run -p runvault-engine --example contract_dump -- --check` both
  verify against `expected.json`.
- Security corpus: 30-vector exfil suite @ 100% block plus live-proxy
  integration tests (`cargo test --workspace`).

## Deployment

- CLI: `cargo install --path crates/runvault-cli` (or `cargo build`).
- Console: `cd web && npm ci && npm run dev|build` (Next.js 16).
- Release: `.github/workflows/release.yml` builds linux/macOS binaries +
  sha256 on `v*` tags — not yet executed (see RELEASE_READINESS.md).
- CI: `.github/workflows/ci.yml` (canonical, currently billing-blocked),
  `.gitlab-ci.yml` (mirror, awaiting GitLab project),
  `scripts/ci-docker.sh` (local Docker substitute, verified working).

## Explicit non-goals (current phase)

- Hosted control plane / multi-tenant SaaS — deferred until design-partner
  evidence (`docs/business/MONETIZATION_STRATEGY.md`).
- Firecracker tier — deferred (ADR-004; needs KVM).
- Rootfs registry pull — `--rootfs` accepts local path/tarball/URL only.
- Windows sandbox tiers — Linux-only (namespace/overlayfs/runsc).
