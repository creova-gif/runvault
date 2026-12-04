import Link from "next/link";
import { Terminal } from "@/components/site/Terminal";

const STEPS = [
  {
    n: "01",
    title: "Scope credentials to origins",
    body: "policy.yaml binds each vault:// scope to exact scheme://host origins. api.github.com can receive your GitHub token; nowhere else can.",
  },
  {
    n: "02",
    title: "Agent egress goes through the broker",
    body: "Point HTTPS_PROXY at runvault proxy. HTTP forward-proxy and HTTPS CONNECT with per-host MITM using a tenant CA the agent's TLS stack trusts.",
  },
  {
    n: "03",
    title: "Every request is decided, injected, scrubbed, receipted",
    body: "Policy evaluates each request. Matching scopes get credentials injected — the agent never sees them. Responses are scrubbed for secret patterns. Every event is hash-chained.",
  },
];

export default function HowItWorksPage() {
  return (
    <div style={{ maxWidth: "var(--container-prose)", margin: "0 auto", padding: "var(--spacing-16) var(--spacing-6)" }}>
      <div className="mono" style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)", textTransform: "uppercase", letterSpacing: "var(--tracking-wide)", marginBottom: "var(--spacing-4)" }}>
        product
      </div>
      <h1 style={{ fontSize: "var(--text-4xl)", lineHeight: "var(--leading-tight)", letterSpacing: "var(--tracking-tight)", margin: "0 0 var(--spacing-6)" }}>
        How RunVault works
      </h1>
      <p style={{ fontSize: "var(--text-xl)", color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: "0 0 var(--spacing-12)" }}>
        A credential broker, not a firewall. RunVault doesn't try to decide what
        agents may do — it decides which credentials may leave, for which
        origins, and proves every decision.
      </p>

      {/* Pipeline diagram */}
      <Terminal>{`agent ──HTTPS_PROXY──▶ runvault proxy ──▶ upstream
              │                        │
              │  never sees secret     ├─ policy.evaluate(origin)
              ▼                        ├─ vault.inject(scope)   [INJECT]
        [REDACTED] ◀── scrubbed ────────┤
                                       └─ tape.append(receipt)  [hash chain]`}</Terminal>

      <div style={{ marginTop: "var(--spacing-12)", display: "flex", flexDirection: "column", gap: "var(--spacing-8)" }}>
        {STEPS.map((s) => (
          <div key={s.n} style={{ display: "flex", gap: "var(--spacing-6)" }}>
            <div className="mono" style={{ fontSize: "var(--text-sm)", color: "var(--color-text-faint)", paddingTop: 4, width: 40, flexShrink: 0 }}>
              {s.n}
            </div>
            <div>
              <h2 style={{ fontSize: "var(--text-xl)", margin: "0 0 var(--spacing-2)" }}>{s.title}</h2>
              <p style={{ color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: 0 }}>
                {s.body}
              </p>
            </div>
          </div>
        ))}
      </div>

      <div style={{ marginTop: "var(--spacing-12)", display: "flex", gap: "var(--spacing-4)", alignItems: "center", flexWrap: "wrap" }}>
        <Link href="/docs" style={{ background: "var(--color-ink-950)", color: "var(--color-paper)", borderRadius: "var(--radius-md)", padding: "var(--spacing-3) var(--spacing-6)", fontWeight: 600, fontSize: "var(--text-base)" }}>
          Quickstart
        </Link>
        <Link href="/cli" style={{ fontSize: "var(--text-base)", fontWeight: 600, textDecoration: "underline", textUnderlineOffset: 4 }}>
          Command reference →
        </Link>
      </div>
    </div>
  );
}
