# IP & Licensing

## Current state (2026-12-12)

- `LICENSE`: proprietary, all rights reserved, © CREOVA. Repo is private.
- Third-party deps: standard crates.io/npm supply chain; `cargo audit`
  gates known-vuln advisories in CI. No copyleft deps identified that
  would force open-sourcing derivative work — re-verify at open-core split.

## Dual-track plan

**Phase A (now):** proprietary. All code, docs, benchmarks, and the
security corpus are CREOVA property. Private-beta users get a license to
use the binary under terms TBD before any external distribution.

**Phase B (planned):** open-core split.

| Layer | License (proposed) | Rationale |
|---|---|---|
| Broker engine, CLI, console, corpus, docs | OSS (MIT or Apache-2.0 — decide at split) | Adoption flywheel, counter-positioning moat, ecosystem trust |
| Hosted control plane, billing, fleet mgmt, enterprise features | Proprietary | The actual revenue surface |

Before splitting: (1) confirm no contributor-IP ambiguities (solo/
internal project to date — verify before accepting external PRs);
(2) re-run license audit on deps; (3) decide trademark/brand terms
separately from code license; (4) update SECURITY.md + CONTRIBUTING.md
for the public repo.

## Protectable assets to track

- `tests/` exfil corpus + `tests/contract/` fixtures — copyrightable
  eval assets; publish deliberately (they're marketing too).
- `docs/evaluation/COMPETITIVE_BENCHMARKS.md` numbers — evidence assets,
  keep methodology reproducible.
- Any novel scrubber/policy algorithms — evaluate patentability with
  counsel before public disclosure (research agenda:
  `docs/research/RESEARCH_AGENDA.md`).
