# Go-to-Market

Status: pre-launch. Private beta via direct outreach only.

## Beachhead

Teams already running coding agents (Devin/Cursor/Codex-style workflows)
that need those agents to call authenticated APIs. The pain is concrete:
either paste secrets into agent env (leak risk) or hand-roll per-agent
credential plumbing (fragile). RunVault is the third option.

## Motion

1. **Private beta (now):** direct outreach to agent-heavy dev teams.
   Success = agents running through `runvault proxy` in a real repo for
   ≥2 weeks, with receipts they can show their security reviewer.
2. **Open-core release (planned):** public engine + CLI + docs. The
   install script and public repo unlock self-serve adoption; Cloud
   waitlist captures monetization intent.
3. **Cloud launch (phase 3):** convert waitlist; sell per-vCPU-sec to
   teams that outgrow localhost.
4. **Enterprise:** compliance-driven sales to regulated teams needing
   Firecracker isolation, SSO, private CA.

## Channels

- Dev content: the 30-vector exfil corpus and hash-chained receipts are
  publishable proof — security-engineering audiences respond to
  reproducible adversarial testing.
- Integrations: agent frameworks and CI systems that spawn untrusted
  code are the natural distribution surface.
- Community: only after open-core split — no community features before
  there's a community (`docs/MOAT.md` network-effects gate).

## Anti-goals

- No growth-hacking metrics that compromise the zero-telemetry promise.
- No marketplace/plugin ecosystem until a real second-party demand signal
  exists.
