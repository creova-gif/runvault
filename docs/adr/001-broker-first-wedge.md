# ADR-001: Broker-first wedge — zero-secret egress credential broker

- **Status:** Accepted
- **Owner:** Justin Mafie
- **Date:** 2026-12-03
- **Deciders:** CEO review (D1-APPROACH), Eng review (D1–D5)

## Context

RunVault's original brief bundled an ephemeral sandbox runtime, a zero-secret
credential broker, a managed cloud, and enterprise deployments. The CEO review
found the sandbox layer is parity-only (E2B ~80ms, Daytona <90ms) while
zero-secret egress brokering is real but fragmented (Sesame, Infisical Agent
Vault, Wanaku, seekrit). The moat directive requires moat work in parallel, not
as a later phase.

## Decision

Phase 1 ships an **open-source, sandbox-agnostic egress credential broker**:
a local Rust proxy that injects `vault://` credentials into authorized egress
requests so agent processes never hold raw secrets. The checkpoint/rollback,
warm-pool, and benchmark moat work proceeds in parallel as the phase-2
foundation, gated on runtime selection.

### Contract decisions (eng review)

- **D1 Structure:** 2-crate Cargo workspace — `runvault-engine` (library) +
  `runvault` CLI (binary). Engine boundary keeps proxy types out of the CLI and
  gives phase-2 runtime a stable plug-in surface.
- **D2 Credentials:** `vault://` scopes resolve from an encrypted file vault at
  `~/.runvault/vault` (age encryption), unlocked once at proxy start, held only
  in broker memory. No OS-keychain dependency (headless agents), no secrets in
  agent env.
- **D3 Scope binding:** credential scopes bind to **host+scheme origin only**.
  Path/method binding deferred — brittle for opaque API paths; revisit if
  corpus shows exfil-via-allowed-host is a real vector.
- **D4 Revocation:** in-flight brokered requests complete; all new requests for
  a revoked scope are denied immediately. Bounded exposure window = one request.
- **D5 Response scrub:** always decode `Content-Encoding` (gzip/br/deflate)
  before scanning response bodies for injected-credential patterns.

### Interception architecture

Two egress paths share one pipeline:

1. **Plain HTTP** — absolute-URI forward proxy; no CA needed.
2. **HTTPS** — CONNECT tunnel terminated by a per-install tenant CA generated
   at `runvault init` (rcgen), stored in `~/.runvault/ca/`. Agents must trust
   it via `SSL_CERT_FILE`/system trust; `runvault doctor` verifies the chain
   and runs a canary brokered call.

Agents that ignore proxy env vars bypass the broker entirely — this is a
documented limitation, surfaced by `doctor`, not silently claimed away.

## Alternatives Considered

- **Full sandbox runtime first** — rejected: multi-month microVM engineering,
  parity perf, no differentiated claim testable in weeks.
- **OS keychain credential storage** — rejected: breaks headless CI and
  non-interactive agents.
- **Path-level scope binding** — rejected for phase 1: authoring burden too
  high; host+scheme matches incumbent broker products.
- **Abort-in-flight revocation** — rejected: corrupts legitimate transfers,
  hard to test deterministically.

## Consequences & Failure Modes

- TLS-interception core (MITM + scrubbing + injection) is **all new code**;
  only `secrets`/`policy`/`tape` vendor from keelway-mcp-gateway. This is the
  highest-risk component — 30-script adversarial corpus is the phase-1 gate.
- Tenant CA is a trust anchor: `runvault init` must make trust installation
  explicit and `doctor` must fail loudly when the agent can't see it.
- Decode-then-scan adds bounded per-response CPU; measured in E6a benchmarks.
- If agents bypass the proxy, zero-secret claims don't apply — `doctor` and
  docs must state this honestly.
