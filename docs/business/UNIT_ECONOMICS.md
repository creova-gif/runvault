# Unit Economics

Status: model only — no revenue, no production infrastructure costs yet.
Numbers below are placeholders to be replaced with measured values; do not
quote them externally.

## Cost drivers (Cloud tier)

| Driver | Basis | Current estimate |
|---|---|---|
| Sandbox compute | vCPU-sec while agent exec runs | Dominated by idle-vs-active ratio; gVisor tier ~90ms/exec overhead measured (E6h) |
| Broker throughput | Requests × MITM inspection cost | Scrubber/policy hot paths benched in `bench.rs`; network path unmeasured |
| Storage | Tape + vault per tenant | Small (JSONL + age-encrypted blobs); negligible at beta scale |
| Support | Founder hours | Largest real cost pre-scale; cap via docs + doctor CLI |

## Revenue drivers

- Sandbox vCPU-sec: price to cover compute + margin; agent workloads are
  bursty so utilization management is the margin lever.
- Broker throughput: cheap to serve (single-digit ms policy eval) — price
  for audit/compliance value, not cost-plus.
- Enterprise: flat annual, anchored on compliance value not usage.

## Margin thesis (unverified)

Local-first architecture means Community users bear their own compute —
zero marginal cost to us. Cloud margin depends on sandbox packing density
and snapshot/rollback efficiency (the <6ms CoW numbers are the enabler:
cheap pause/resume = high utilization = margin). Validate with real fleet
telemetry in phase 3 before quoting prices publicly.
