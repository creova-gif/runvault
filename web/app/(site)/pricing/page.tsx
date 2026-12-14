import Link from "next/link";

const TIERS = [
  {
    name: "Community",
    price: "Free",
    status: "available now",
    features: [
      "Local broker + sandbox runtime (Rust binary)",
      "Hash-chained receipts + offline verify",
      "30-vector exfil corpus in CI",
      "Python SDK (sdk/runvault.py)",
      "OverlayFS snapshots: ~6ms rollback",
      "Local console (this site, self-hosted)",
    ],
    cta: { label: "Install", href: "/docs" },
    highlight: false,
  },
  {
    name: "Cloud",
    price: "Per-vCPU-second",
    status: "planned — phase 3",
    features: [
      "Hosted broker + sandbox fleet",
      "Web console at app.runvault.dev",
      "Team scopes, members, audit export",
      "gVisor isolation tier",
      "Usage-based billing",
    ],
    cta: { label: "Join waitlist", href: "mailto:hello@runvault.dev" },
    highlight: true,
  },
  {
    name: "Enterprise",
    price: "Contact us",
    status: "planned",
    features: [
      "Firecracker isolation tier",
      "SSO/SAML, org policy management",
      "Private CA + upstream root control",
      "SLA + dedicated support",
      "Air-gapped deployment option",
    ],
    cta: { label: "Contact", href: "mailto:hello@runvault.dev" },
    highlight: false,
  },
];

export default function PricingPage() {
  return (
    <div style={{ maxWidth: "var(--container-app)", margin: "0 auto", padding: "var(--spacing-16) var(--spacing-6)" }}>
      <div className="mono" style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)", textTransform: "uppercase", letterSpacing: "var(--tracking-wide)", marginBottom: "var(--spacing-4)" }}>
        pricing
      </div>
      <h1 style={{ fontSize: "var(--text-4xl)", lineHeight: "var(--leading-tight)", letterSpacing: "var(--tracking-tight)", margin: "0 0 var(--spacing-4)" }}>
        Start free. Scale when the agents do.
      </h1>
      <p style={{ fontSize: "var(--text-lg)", color: "var(--color-text-muted)", margin: "0 0 var(--spacing-12)", maxWidth: 640 }}>
        The local broker is free — no account, no telemetry. An open-core
        release is planned; today the code is proprietary. Cloud
        and Enterprise tiers are on the roadmap; nothing below is shipping today
        unless marked available.
      </p>

      <div
        style={{
          display: "grid",
          gridTemplateColumns: "repeat(auto-fit, minmax(300px, 1fr))",
          gap: "var(--spacing-6)",
          marginBottom: "var(--spacing-12)",
        }}
      >
        {TIERS.map((t) => (
          <div
            key={t.name}
            style={{
              background: "var(--color-surface)",
              border: t.highlight ? "2px solid var(--color-ink-950)" : "1px solid var(--color-border)",
              borderRadius: "var(--radius-lg)",
              padding: "var(--spacing-6)",
              display: "flex",
              flexDirection: "column",
            }}
          >
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "baseline" }}>
              <h2 style={{ fontSize: "var(--text-xl)", margin: 0 }}>{t.name}</h2>
              <span
                className="mono"
                style={{
                  fontSize: "var(--text-xs)",
                  color: t.status === "available now" ? "var(--color-ink-950)" : "var(--color-text-faint)",
                  border: "1px solid var(--color-border-strong)",
                  borderRadius: "var(--radius-full)",
                  padding: "2px var(--spacing-3)",
                  textTransform: "uppercase",
                  letterSpacing: "var(--tracking-wide)",
                }}
              >
                {t.status}
              </span>
            </div>
            <div className="mono" style={{ fontSize: "var(--text-2xl)", fontWeight: 700, margin: "var(--spacing-4) 0 var(--spacing-6)" }}>
              {t.price}
            </div>
            <ul style={{ listStyle: "none", padding: 0, margin: "0 0 var(--spacing-8)", flex: 1, display: "flex", flexDirection: "column", gap: "var(--spacing-2)" }}>
              {t.features.map((f) => (
                <li key={f} style={{ fontSize: "var(--text-sm)", color: "var(--color-text-muted)", display: "flex", gap: "var(--spacing-2)" }}>
                  <span aria-hidden style={{ color: "var(--color-ink-950)" }}>✓</span>
                  {f}
                </li>
              ))}
            </ul>
            <Link
              href={t.cta.href}
              style={{
                display: "block",
                textAlign: "center",
                background: t.highlight ? "var(--color-ink-950)" : "transparent",
                color: t.highlight ? "var(--color-paper)" : "var(--color-ink-950)",
                border: t.highlight ? "none" : "1px solid var(--color-border-strong)",
                borderRadius: "var(--radius-md)",
                padding: "var(--spacing-3) var(--spacing-4)",
                fontWeight: 600,
                fontSize: "var(--text-sm)",
              }}
            >
              {t.cta.label}
            </Link>
          </div>
        ))}
      </div>

      <p style={{ fontSize: "var(--text-sm)", color: "var(--color-text-faint)" }}>
        Questions about Cloud pricing? The billing model (per-vCPU-second for
        sandbox runtime + broker throughput) is being finalized — see the CEO
        plan in the repo for the current thinking.
      </p>
    </div>
  );
}
