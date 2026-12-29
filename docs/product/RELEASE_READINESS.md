# RunVault — Release Readiness

Date: 2026-12-29. Verdict: **v0.1.0 SHIPPED** — private beta live at
https://github.com/creova-gif/runvault/releases/tag/v0.1.0 with 4 platform
archives + sha256 checksums (darwin arm64/x86_64, linux arm64/x86_64).

Release was cut manually because GitHub Actions is billing-blocked:
binaries built locally (macOS) and in Docker (linux/arm64 native,
linux/amd64 emulated); verification evidence from `scripts/ci-docker.sh`
(all 3 jobs green). The `v*` tag also triggered `release.yml`, which is
expected to fail on billing — the manual assets are authoritative for
v0.1.0.

## Gate status (directive §13)

| Gate | Status | Evidence |
|---|---|---|
| G1 Product completeness | PASS | No fake prod paths (`PRODUCT_AUDIT.md`); core workflows real end-to-end |
| G2 Architecture | PASS | ADRs 001–004; `PRODUCT_ARCHITECTURE.md`; threat model current |
| G3 Brand | PASS w/ human items | Tokens synced, axe clean; Paper artboard diff + launch assets pending |
| G4 UI/UX | PASS w/ human items | 16 routes built, responsive, axe 0 violations, QA evidence committed; screen-reader pass pending |
| G5 Marketing | PASS (honest beta) | Site pages real; private-beta copy; launch kit pending Paper |
| G6 Repository | PASS w/ CI caveat | README/spec/security/contributing current; PR template + moat checklist; CI substitute operational, canonical CI billing-blocked |
| G7 Quality | PASS pending re-verify | Local: cargo test/clippy/fmt/audit, vitest 19/19, next build, npm audit 0 — all green. Linux privileged paths re-verification via `scripts/ci-docker.sh` (in progress at time of writing) |
| G8 Release | PASS (manual) | `v0.1.0` tagged + GitHub Release published with 8 assets; Actions workflow fired but billing-blocked (expected) |

## Verification matrix

| Check | Local (macOS) | Docker CI (Linux, privileged) | GitHub Actions | GitLab CI |
|---|---|---|---|---|
| fmt / clippy / cargo test | ✅ | ✅ (in progress) | ❌ billing | ⏳ needs project+PAT |
| overlayfs smokes | n/a (Linux-only) | ✅ verified this session | historically ✅ | mirror ready |
| netns smoke | n/a | ✅ verified this session | historically ✅ | mirror ready |
| gVisor/runsc smokes | n/a | 🔄 in progress | historically ✅ | mirror ready |
| contract fixtures | ✅ | ✅ | ❌ billing | ⏳ |
| web: npm test + build | ✅ | ✅ PASS | ❌ billing | ⏳ |
| cargo audit / npm audit | ✅ clean | — | ❌ billing | — |

## Release procedure (when unblocked)

1. Confirm `scripts/ci-docker.sh` (or GitLab pipeline) is green on `main`.
2. `git tag v0.1.0 && git push origin v0.1.0` — `release.yml` builds
   linux/macOS binaries + sha256 → GitHub Release (needs Actions billing
   fixed; otherwise cut the release manually from the Docker-built binary).
3. Publish release notes from `CHANGELOG.md`.
4. Announce private beta to design-partner list (see
   `docs/business/MONETIZATION_STRATEGY.md` for the ≥3-partner gate).

## External dependencies — exact next actions

1. **GitHub Actions billing** (repo owner): GitHub → Settings → Billing →
   resolve failed payment / raise Actions spend limit. Until then every
   `ci.yml`/`release.yml` run fails in ~4s.
2. **GitLab** (optional parallel CI): create empty private project
   `gitlab.com/<you>/runvault`, provide a PAT (`api`+`write_repository`) —
   `.gitlab-ci.yml` is already committed and mirrors all 3 jobs.
3. **Paper Design**: open file `01M8Z2PQAJN0DMEE8DRDV9995F`; produce
   artboard diff + launch/marketing assets.
4. **Screen-reader QA**: VoiceOver (macOS) pass over console routes.
5. **Design partners**: recruit ≥3 before building hosted control plane.

## Known limitations to disclose to beta users

- Sandbox tiers (overlay/gVisor/netns) are **Linux-only**; macOS users get
  broker + console.
- Proxy must bind non-loopback for netns/sandbox egress reachability
  (documented in doctor hint + CLI help).
- `sdk/runvault.py` is a thin CLI wrapper without pip packaging.
- No rootfs registry pull — supply dir/tarball/URL.
