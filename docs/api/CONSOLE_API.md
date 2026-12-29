# Console API

The Next.js console (`web/`) exposes two HTTP endpoints. Everything else
is server-rendered: dynamic pages (`/receipts`, `/policy`, `/scopes`,
`/doctor`, `/simulate`, `/live`) read `~/.runvault` directly at request
time — the same files the CLI reads. There is no separate backend and no
auth (local single-operator tool; do not expose the console beyond
localhost without a reverse proxy + auth).

## `GET /api/tape`

Returns the receipt tape for the live feed — the same data as
`runvault logs`, capped at the last 200 entries.

Response `200`:

```json
{
  "entries": [ { "seq": 1, "ts": "...", "verdict": "allow", "...": "..." } ],
  "tapePath": "/Users/you/.runvault/tape.jsonl",
  "missing": false
}
```

`missing: true` means no tape exists yet (fresh install).

## `POST /api/simulate`

Dry-run an egress request against the loaded policy — mirrors
`runvault simulate`.

Request body:

```json
{ "method": "GET", "url": "https://api.openai.com/v1/chat" }
```

- `method` optional, defaults `GET` (uppercased).
- `url` required; must parse as a URL.

Responses:

- `200` — `{ request, origin, verdict, scope, policyPath }` where
  `verdict` is the policy decision and `scope` is `vault://<name>` or
  `null`.
- `400` — invalid JSON body, missing `url`, or unparseable URL.
- `404` — `{ error: "no policy file found", searched }` when no policy
  exists under `~/.runvault`.

## Data sources

Both routes and all dynamic pages resolve state through `web/lib/*`
helpers (`tape.ts`, `policy.ts`, …) which read `~/.runvault`. The policy
engine in `web/lib/policy.ts` is contract-tested against the Rust engine
via `tests/contract/` fixtures — keep it in sync; never fork semantics.
