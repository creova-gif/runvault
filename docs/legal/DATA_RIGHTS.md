# Data Rights

## What RunVault touches

- **Secrets:** user credentials stored age-encrypted in `~/.runvault`.
  Never leaves the machine in Community tier; never logged, never in
  receipts, never sent to us.
- **Tape:** hash-chained JSONL receipt log — metadata only (method,
  origin, path, status, byte counts, verdicts). No bodies, no headers,
  no credential material by construction.
- **Policy/vault config:** user-authored YAML; portable formats.

## Community tier guarantees

- Zero telemetry. The binary makes no network calls except the egress it
  brokers.
- User owns their tape and vault outright; export is plain files.

## Cloud tier (planned) — rules we will hold ourselves to

- Tape sync to hosted audit view is **opt-in per tenant**, never default.
- No training on customer tape/policy/vault data, ever. If aggregate,
  anonymized benchmarks are ever pursued, they require explicit opt-in
  and a published methodology (`docs/evaluation/EVALUATION_METHODOLOGY.md`).
- Tenant isolation at the sandbox layer; deletion on offboarding is
  verified, not promised.

## Beta participants

Private-beta terms (TBD before external distribution) must grant CREOVA
no rights to user secrets or tape contents beyond what's needed to
provide support the user requests.
