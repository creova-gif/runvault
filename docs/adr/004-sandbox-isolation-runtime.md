# ADR-004: Sandbox isolation runtime — namespaces default, gVisor tier, Firecracker deferred

- **Status:** Accepted (gVisor tier implemented and CI-verified
  2026-12-06 — real `runsc` smoke job passes; ~80–100ms per full
  container-lifecycle exec, see COMPETITIVE_BENCHMARKS.md E6h)
- **Date:** 2026-12-04
- **Deciders:** RunVault engineering
- **Supersedes:** none (extends ADR-003)

## Context

`PROJECT_SPEC.md` gates on cold-start <200ms (warm <50ms) and the product
sells "ephemeral sandboxes for agent-first infra." ADR-003 shipped the
filesystem layer (OverlayFS CoW snapshot/rollback). The open question is
the **isolation runtime**: how `sandbox exec` separates untrusted agent
code from the host.

Candidates:

| Runtime | Isolation | Cold start | Snapshot/restore | Portability |
|---|---|---|---|---|
| Linux namespaces (`unshare`) | Weak — kernel shared, syscall surface exposed | ~1ms | n/a (FS CoW already O(1)) | Any Linux w/ userns |
| gVisor (`runsc`) | Strong — userspace kernel intercepts syscalls | ~100–200ms | Platform-dependent | Linux, no KVM needed |
| Firecracker microVM | Strongest — hardware virt boundary | ~125ms+ | ~snapshot/restore fast but complex | Needs /dev/kvm |

## Decision

**Tiered runtime, selected per-sandbox via `--runtime`:**

1. **`local` (default, phase-2b now):** user+mount+pid namespaces via
   `unshare -Urm` + OverlayFS CoW (ADR-003). Already implemented behind
   `sandbox exec --isolate`. Honest label: *development/CI grade*, not a
   multi-tenant security boundary.
2. **`gvisor` (next):** `runsc` integration when the isolation tier is
   needed — no KVM dependency, fits laptops and CI. Target: do not
   regress warm-start past the <50ms gate without measurement.
3. **`firecracker` (deferred to phase-3/hosted):** only when the
   serverless-cloud SKU needs hardware isolation at scale. Requires KVM
   hosts, snapshot management, and a control plane — its own ADR when
   the hosted runtime is scheduled.

Rationale: the moat (transactional FS rollback) is runtime-agnostic —
OverlayFS CoW works under all three. Choosing namespaces first keeps the
open-source local tier dependency-free and ships the DX loop now; the
tiered flag preserves the upgrade path without rewriting the `Sandbox`
API. gVisor before Firecracker because it needs no KVM and covers the
"stronger isolation on commodity hosts" gap; Firecracker's complexity is
only justified by the hosted multi-tenant SKU.

## Consequences

- `sandbox exec --isolate` (namespaces) is the shipping default; docs and
  marketing must call it *namespace isolation*, never "VM" or
  "sandboxed" unqualified.
- `Sandbox::exec_isolated` gains a runtime selector; the OverlayFS
  snapshot/rollback path is unchanged across tiers.
- gVisor tier requires `runsc` detection in `doctor` (done) and a rootfs
  story — v1 shipped 2026-12-06: `sandbox create --rootfs <dir|tarball|url>`
  seeds `lower/` before the overlay mounts (`https?://` tarball URLs are
  fetched with curl; the user supplies the source explicitly — no
  registry/auth support yet, `docker export`/`skopeo copy oci`→dir are the
  image-prep path), and `exec_gvisor` skips the
  host-userland bind mounts when a real rootfs is present. Empty-lower
  sandboxes keep the read-only host bind-mount stopgap.
- Cold-start claims remain **unverified** until `sandbox_bench` and a
  runtime-start benchmark run on Linux CI — no perf numbers may be
  published before then (E6 gate).
- Network namespace + veth plumbing forces egress through
  `runvault proxy` at the kernel level rather than via env vars.
  `exec --netns` works on both the local exec path and the gVisor tier:
  for gVisor, runsc runs inside the veth netns with `--network=host`
  (its OCI network namespace cannot join an existing one), so the
  container's only interface is veth_s — no default route, gateway-only
  reachability. Env-var egress (`--egress`) remains bypassable by
  agents that ignore proxy env; `--netns` is the fail-closed path.

## Moat linkage

MOAT-ROLLBACK stays M2: the FS CoW mechanism is proven in code; latency
verification on Linux is the M3 gate. Runtime tiering is counter-
positioning (D): local-first open core vs hosted competitors that require
their cloud for isolation.
