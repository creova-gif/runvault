# ADR-003: Phase-2a — OverlayFS copy-on-write sandbox filesystem

- **Status:** Accepted
- **Date:** 2026-12-04
- **Deciders:** RunVault engineering

## Context

The product spec (`PROJECT_SPEC.md`) requires ephemeral sandboxes with
OverlayFS snapshot/rollback and sub-200ms cold start. Phase-1 shipped the
egress credential broker (`runvault-engine`, `runvault proxy`). Phase-2a
adds the filesystem half of the sandbox: a per-sandbox OverlayFS mount
whose upper directory can be rotated to create O(1) snapshots and restored
to implement rollback.

## Decision

New crate `crates/runvault-runtime` owning sandbox lifecycle:

- `Sandbox::create(root, label)` — allocates
  `<root>/sandboxes/<id>/{lower,upper,work,merged}` and mounts
  `overlay` with `lowerdir=lower`, `upperdir=upper`, `workdir=work`.
- `Sandbox::snapshot(label)` — unmounts `merged`, moves `upper` →
  `snaps/<seq>/upper`, creates a fresh `upper`/`work`, remounts, and
  writes `snaps/<seq>/meta.json` (seq, label, unix timestamp).
- `Sandbox::rollback(seq)` — unmounts, moves the live `upper` aside to
  `snaps/discarded-<ts>/`, moves `snaps/<seq>/upper` back to `upper`,
  remounts. Post-snapshot writes are discarded — standard snapshot
  semantics.
- `Sandbox::exec(cmd)` — runs a command with `cwd = merged`. **v1 scope
  honesty:** this is filesystem CoW only, not VM/namespace isolation.
  Process isolation lands in phase-2b; until then `exec` is documented as
  "trusted-code filesystem sandbox," never marketed as a security
  boundary.

Mounts are performed via `mount(8)`/`umount(8)` through `std::process`.
Inside unprivileged user namespaces (`unshare -rm`) overlay mounts are
permitted on mainstream kernels; the CLI detects this and reports a clear
error when overlayfs is unavailable (e.g. macOS dev machines — tests are
`cfg(target_os = "linux")`-gated and skip cleanly elsewhere).

Snapshot state lives in `snaps/` **outside** the merged view so snapshots
are invisible to sandboxed code.

## Alternatives considered

- **Copy-up snapshot (cp -a upper)**: simple, no remount, but O(bytes
  written) — fails the rollback-latency moat at any real workload size.
- **Device-mapper thin-provisioning / zvols**: true block-level CoW, but
  requires privileged daemon and kernel modules — rejected for v1
  portability.
- **FUSE (e.g. overlayfs-fuse, gocryptfs-style)**: portable to macOS but
  adds a FUSE dependency and is materially slower; revisit only if
  unprivileged overlay proves unreliable in CI.

## Consequences

- Snapshot/rollback cost ≈ umount+mount ≈ single-digit ms locally —
  well inside the <100ms rollback budget; must be measured on Linux CI
  before any claim is published (E6 benchmark gate).
- Renaming `upper` while mounted is unsafe (kernel caches paths), so
  every snapshot/rollback pays one remount. Acceptable at agent
  workload cadences.
- `workdir` must be on the same filesystem as `upperdir`; both live under
  the sandbox root.
- Upper dirs accumulate per snapshot; `sandbox gc` (deleting merged
  uppers for rolled-back states) is a follow-up.
- The runtime crate is deliberately small and sync — it will later host
  the VM/namespace isolation layer behind the same `Sandbox` API.

## Moat linkage

M2 (transactional rollback prototype) → target M3 (verified <100ms
rollback on reproducible Linux benchmark). See
`docs/strategy/moat-register.yaml`.
