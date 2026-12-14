const ENTRIES = [
  {
    date: "2026-12-14",
    title: "gVisor tier + fail-closed netns egress",
    body: "sandbox exec --runtime gvisor runs real runsc over the sandbox overlay (~80–100ms/exec, CoW writes preserved). --netns composes with both tiers: a per-exec veth pair with no NAT means the only reachable host address is the proxy gateway — agents that ignore proxy env vars have no route off-host at all. --rootfs accepts local dir/tarball or an https tarball URL.",
  },
  {
    date: "2026-12-12",
    title: "TS↔Rust policy contract test",
    body: "Shared fixtures (tests/contract/cases.json) diff the console's TypeScript policy/receipt ports against engine output — verdict drift now fails CI instead of silently diverging. 19 vitest cases, all passing.",
  },
  {
    date: "2026-12-12",
    title: "Proprietary license + dual-track plan",
    body: "All-rights-reserved LICENSE for the private beta. Open-core split planned: broker engine + CLI + console go open source; hosted control plane and billing stay proprietary. Public copy updated to match — no open-source claims until the split ships.",
  },
  {
    date: "2026-12-04",
    title: "Console surfaces for receipts, policy, scopes, simulate, doctor",
    body: "The local console now covers the full phase-1 surface: live egress feed, hash-chain receipt proof, policy inspection, vault:// scope cards, dry-run simulate, and doctor health checks — all reading the same ~/.runvault state as the CLI.",
  },
  {
    date: "2026-12-04",
    title: "Marketing site scaffold",
    body: "Light-theme site: homepage, how-it-works, security posture, docs quickstart, CLI reference, pricing (Community available; Cloud/Enterprise marked planned), and changelog.",
  },
  {
    date: "2026-12-03",
    title: "ADR-004: tiered sandbox isolation",
    body: "local (namespaces+overlay) ships now, gVisor is the next tier, Firecracker deferred to the hosted SKU. --runtime flag wired; unimplemented tiers fail honestly.",
  },
  {
    date: "2026-12-03",
    title: "Phase-2a: OverlayFS sandbox runtime",
    body: "Per-sandbox overlay mounts with O(1) snapshot/rollback via upper-dir rotation. Verified on Linux CI: snapshot p50 ~6ms, rollback p50 ~5.9ms.",
  },
  {
    date: "2026-12-03",
    title: "Post-quantum vault identities",
    body: "Migrated vault encryption to age::pq (ML-KEM+X25519 hybrid). Legacy X25519 vaults still decrypt.",
  },
  {
    date: "2026-12-03",
    title: "Phase-1 broker wedge complete",
    body: "Egress interceptor (HTTP forward proxy + HTTPS CONNECT MITM), 30-vector exfil corpus at 100% block, hash-chained receipts, CLI surface, CI green. Private beta — open-core release planned.",
  },
];

export default function ChangelogPage() {
  return (
    <div style={{ maxWidth: "var(--container-prose)", margin: "0 auto", padding: "var(--spacing-16) var(--spacing-6)" }}>
      <div className="mono" style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)", textTransform: "uppercase", letterSpacing: "var(--tracking-wide)", marginBottom: "var(--spacing-4)" }}>
        changelog
      </div>
      <h1 style={{ fontSize: "var(--text-4xl)", lineHeight: "var(--leading-tight)", letterSpacing: "var(--tracking-tight)", margin: "0 0 var(--spacing-4)" }}>
        What shipped, in order
      </h1>
      <p style={{ fontSize: "var(--text-lg)", color: "var(--color-text-muted)", margin: "0 0 var(--spacing-12)" }}>
        Reverse chronological. Benchmarks linked are measured CI numbers, not projections.
      </p>

      <div style={{ display: "flex", flexDirection: "column", gap: "var(--spacing-8)" }}>
        {ENTRIES.map((e) => (
          <article
            key={e.title}
            style={{
              borderLeft: "2px solid var(--color-border-strong)",
              paddingLeft: "var(--spacing-6)",
            }}
          >
            <div className="mono" style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)", marginBottom: "var(--spacing-1)" }}>
              {e.date}
            </div>
            <h2 style={{ fontSize: "var(--text-xl)", margin: "0 0 var(--spacing-2)" }}>{e.title}</h2>
            <p style={{ color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: 0, fontSize: "var(--text-sm)" }}>
              {e.body}
            </p>
          </article>
        ))}
      </div>
    </div>
  );
}
