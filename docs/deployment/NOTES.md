# Deployment

RunVault v0.1.0 is a **local single-operator tool** — there is no hosted
service to deploy. "Deployment" means installing the binary and running
the broker + console on the operator's machine (or a dedicated Linux
host/VM for sandbox tiers).

## Install

From a GitHub Release archive (`runvault-v0.1.0-<target>.tar.gz`):

```bash
tar -xzf runvault-v0.1.0-*.tar.gz
cd runvault-v0.1.0-*/
sha256sum -c ../runvault-v0.1.0-*.sha256   # linux
# macOS: shasum -a 256 -c ../runvault-v0.1.0-*.sha256
sudo install -m 755 runvault /usr/local/bin/
runvault --version
```

Or from source: `cargo install --path crates/runvault-cli` (requires Rust).

## Run

```bash
runvault init                 # ~/.runvault + CA
runvault vault init
runvault vault add OPENAI_API_KEY sk-...   # age-encrypted at rest
runvault proxy --listen 127.0.0.1:8787     # broker
runvault doctor               # verifies CA + interception
```

Console (optional): `cd web && npm ci && npm run build && npm start`.

Agent wiring: `HTTPS_PROXY=http://127.0.0.1:8787` +
`SSL_CERT_FILE=~/.runvault/ca/ca.pem` (+ `REQUESTS_CA_BUNDLE`,
`NODE_EXTRA_CA_CERTS` for those stacks).

## Sandbox tiers (Linux only)

- OverlayFS snapshots/rollback — default `sandbox exec`.
- `--runtime gvisor` — needs `runsc` on PATH
  (`https://gvisor.dev/docs/user_guide/install/`).
- `--netns` — needs `iproute2` + `iptables` + `CAP_NET_ADMIN` (root or
  sudo); proxy must listen on a non-loopback address.
- `--rootfs <dir|tarball|https://…>` — supply the guest userland.

## State & backup

Everything lives in `~/.runvault/`: `vault` (age-encrypted), `ca/`,
`policy.*`, `tape.jsonl` (hash-chained receipts), `sandboxes/`.
Back up the directory to preserve vault + tape; the CA can be regenerated
but agents must re-trust the new cert.

## Not yet

- Hosted/multi-tenant deployment — deliberately deferred (see
  `docs/business/MONETIZATION_STRATEGY.md` partner gate).
- Windows sandbox tiers; rootfs registry pull; Actions-based release
  pipeline (billing-blocked — manual releases via Docker builds).
