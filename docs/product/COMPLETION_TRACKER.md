# RunVault — Product Completion Tracker

Living document. Statuses: Not started / Investigating / In progress /
Implemented / Testing / PR open / Approved / Merged / Deployed / Verified.
Nothing is "complete" until verified end-to-end. Last updated: 2026-12-28.

## Product summary (verified state)

RunVault is a **proprietary, private-beta** zero-secret egress credential
broker + ephemeral sandbox runtime for AI agents (Rust workspace + Next.js
console). License: all rights reserved; open-core split documented but not
executed (`docs/legal/IP_AND_LICENSING.md`).

## Feature tracker

| Feature | State | Evidence / notes | Blockers |
|---|---|---|---|
| Egress proxy (HTTP forward + HTTPS CONNECT MITM) | Verified | 30-vector exfil corpus @100% block; live-proxy integration tests; `cargo test` green locally | GitHub CI blocked (billing); Docker CI substitute in progress |
| Credential vault (age PQ-encrypted) | Verified | `runvault vault` init/add/list; secrets never leave engine | — |
| Policy engine + scope binding | Verified | `tests/contract/cases.json` shared fixtures; TS↔Rust contract test (19 vitest cases) | — |
| Receipt tape (hash-chained JSONL + verify) | Verified | `receipt verify` detects tampering; contract fixtures cover hash | — |
| CLI surface (init/vault/proxy/doctor/logs/simulate/caps/demo/sandbox) | Verified | All subcommands implemented; doctor checks CA+interception | — |
| Sandbox FS — OverlayFS CoW snapshots/rollback | Verified (Linux CI historically) | ~6ms snapshot/rollback measured; namespace isolation tier | Re-verification pending via Docker CI |
| Sandbox tier: gVisor (`runsc`) | Implemented, CI-verified historically | Real OCI exec; rootfs dir/tarball/URL; ~80–100ms/exec | Same |
| Sandbox tier: fail-closed netns egress | Implemented | veth /30, no default route; composes with gVisor via `runsc --network=host` inside netns | Same — smoke written, awaiting runner |
| Rootfs images | Implemented | `--rootfs <dir|tarball|https-url>`; curl fetch; no registry/auth yet | Registry/pull path not built (documented gap) |
| Python SDK (`sdk/runvault.py`) | Verified | create/exec/snapshot/rollback wrappers; now pip-installable via `sdk/pyproject.toml` | — |
| Web console (Next.js 16 + React 19) | Verified locally | 14–16 routes; axe-core 0 violations; offline indicator; design tokens enforced | Paper artboard diff + screen-reader pass are human tasks |
| Marketing site pages | Implemented | Public pages in `web/` | Copy must stay honest re: private beta (done in 055773d) |
| Contract test TS↔Rust | Verified | `web/lib/contract.test.ts` 19 cases + `contract_dump --check` in CI | — |
| npm audit | Verified | 0 vulnerabilities after Next 16 upgrade | — |
| cargo audit | Verified | Clean after serde/p521 bumps | — |
| Release workflow (`v*` tags → binaries + sha256) | Implemented, untested on Actions | `.github/workflows/release.yml`; v0.1.0 released manually (Actions billing) — workflow itself still unverified | Actions billing |
| GitLab CI mirror (`.gitlab-ci.yml`) | Implemented | Mirrors ci.yml 3 jobs | Optional now — canonical Actions is green |
| Docker CI (`scripts/ci-docker.sh`) | Verified | All 3 jobs PASS in privileged Linux containers (rust incl. overlayfs+netns smokes, gvisor incl. runsc+rootfs+netns smokes, web build) — 2026-12-29 | — |
| Hosted control plane + billing | Not started | Deliberately deferred — gated on ≥3 design partners (`docs/business/MONETIZATION_STRATEGY.md`) | External: customer evidence |
| Rootfs registry/pull | Not started | `--rootfs` accepts local/URL only | Design decision needed |
| Firecracker tier | Not started | Deferred per ADR-004 (needs KVM; hosted SKU justification) | — |

## Release gates (directive §13) — honest status

- **G1 Product completeness:** core workflows real; no fake prod paths found
  in audit. Sandbox tiers Linux-only — macOS users get broker+console.
- **G2 Architecture:** ADRs 001–004 current; THREAT_MODEL.md current.
- **G3 Brand:** Paper file `01M8Z2PQAJN0DMEE8DRDV9995F` is source of truth;
  tokens.css/tokens.json synced; axe clean. Formal artboard diff pending (human).
- **G4 UI/UX:** responsive + a11y verified via axe + manual QA evidence in
  `docs/design/qa-evidence/`. Screen-reader pass pending (human).
- **G5 Marketing:** site live in `web/`; honest private-beta copy; no fake
  claims. Launch assets not yet produced (Paper task).
- **G6 Repository:** README/spec/security/contributing current as of
  `1e88ac6`; PR template has moat checklist. CI operational via
  `scripts/ci-docker.sh` — all 3 jobs green 2026-12-29 (canonical GitHub
  Actions still billing-blocked; GitLab mirror awaiting credentials).
- **G7 Quality:** cargo test/clippy/fmt/audit + vitest + next build green
  locally AND in Docker CI (Linux privileged paths: overlayfs, netns,
  runsc exec/rootfs/netns smokes all PASS). Real bug found+fixed: gVisor
  netns exec used `ip netns exec` which strips cgroup mounts → switched
  to `nsenter --net=`.
- **G8 Release:** `release.yml` ready; `v0.1.0` unblocked for manual cut —
  Docker CI provides the green signal; GitHub Release assets can be built
  locally/in-container without Actions.

## External dependencies (cannot be completed by agent)

1. ~~**GitHub Actions billing**~~ — RESOLVED 2026-12-29: repo went public,
   Actions free tier applies; run 52617515560 all-green.
2. **GitLab PAT or empty project** — to activate `.gitlab-ci.yml` mirror.
3. **Paper Design access** — artboard diff + marketing asset production.
4. **Screen-reader / formal design review** — human QA.
5. **Design partners** — gate for hosted control plane (monetization).
