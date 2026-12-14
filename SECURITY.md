# Security Policy

RunVault is a zero-secret egress credential broker. Its threat model lives in
[`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md); architecture decisions are in
[`docs/adr/`](docs/adr/).

## Reporting a vulnerability

Please do not open public issues for security reports. Email the maintainer
listed in the repository metadata, or use GitHub's private vulnerability
reporting (Security → Report a vulnerability) if enabled.

## Security invariants (phase 1)

These are enforced by tests and must not regress:

- Agents never receive raw credential material — secrets are injected
  broker-side only, bound to `scheme://host[:port]` origins (D3, ADR-001).
- Agent-supplied `Authorization`/`Proxy-Authorization` headers are denied
  (`reject_agent_credentials`).
- Responses are decoded (`Content-Encoding`) before secret-pattern scanning;
  undecodable or oversized bodies fail closed (D5).
- The 30-vector adversarial corpus (`crates/runvault-engine/tests/exfil_corpus.rs`)
  must stay at 100% block.
- The receipt tape is hash-chained; `runvault receipt verify` detects tampering.
- Vault material is age-encrypted (PQ hybrid identity preferred) at rest,
  mode 0600, unlocked only in broker memory.

## Known limitations

- Bodies >8 MiB fail closed rather than streaming-scrub (phase-1.5 item).
- Plain-HTTP forward proxying sends credentials to the origin in cleartext —
  prefer HTTPS scopes; the broker cannot encrypt upstream hops.
- Agents that bypass `HTTP(S)_PROXY` env vars are contained only inside
  `sandbox exec --netns` (fail-closed: no route off-host except the proxy
  gateway). Plain `sandbox exec`/`exec_env` remains bypassable — use
  `--netns` for untrusted agents; `runvault doctor` detects misconfiguration.
- The tenant CA private key lives on disk under `~/.runvault/ca` — an
  attacker with host access can mint certificates the agent would trust.
  Host compromise is outside the broker's threat model.
