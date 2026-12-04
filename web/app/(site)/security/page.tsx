import { Terminal } from "@/components/site/Terminal";

const SECTIONS = [
  {
    title: "Threat model",
    body: "The agent is untrusted. It may be prompt-injected, compromised, or simply buggy. RunVault assumes the agent will try — accidentally or deliberately — to exfiltrate credentials through allowed hosts, encoded channels, or smuggled auth headers.",
  },
  {
    title: "Adversarial corpus",
    body: "30 named attack vectors run on every commit: subdomain-suffix and userinfo origin confusion, scheme downgrade, port confusion, wildcard abuse, agent-credential smuggling, and secret encodings (raw, JSON, URL, double-URL, base64, hex, chunked drip, PEM, AWS/GitHub token patterns). Current result: 30/30 blocked.",
  },
  {
    title: "Tamper-evident tape",
    body: "Every request produces a receipt chained by SHA-256: each entry commits to its predecessor's hash. Modify any historical entry and every subsequent hash breaks. Verify offline with runvault receipt verify — no trust in the broker required.",
  },
  {
    title: "Honest residual risks",
    body: "The tenant CA private key lives on disk (documented in SECURITY.md). Env-var proxy config is bypassable by agents that ignore it — network-namespace enforcement is the phase-2 hardening path. The MITM terminates TLS at the broker: it sees plaintext by design; scope it accordingly.",
  },
];

export default function SecurityPage() {
  return (
    <div style={{ maxWidth: "var(--container-prose)", margin: "0 auto", padding: "var(--spacing-16) var(--spacing-6)" }}>
      <div className="mono" style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)", textTransform: "uppercase", letterSpacing: "var(--tracking-wide)", marginBottom: "var(--spacing-4)" }}>
        security & trust
      </div>
      <h1 style={{ fontSize: "var(--text-4xl)", lineHeight: "var(--leading-tight)", letterSpacing: "var(--tracking-tight)", margin: "0 0 var(--spacing-6)" }}>
        Security posture, stated plainly
      </h1>
      <p style={{ fontSize: "var(--text-xl)", color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: "0 0 var(--spacing-12)" }}>
        RunVault is early. This page lists what is enforced today, what is
        tested, and what is explicitly not claimed.
      </p>

      <div style={{ display: "flex", flexDirection: "column", gap: "var(--spacing-8)", marginBottom: "var(--spacing-12)" }}>
        {SECTIONS.map((s) => (
          <section key={s.title}>
            <h2 style={{ fontSize: "var(--text-xl)", margin: "0 0 var(--spacing-2)" }}>{s.title}</h2>
            <p style={{ color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: 0 }}>{s.body}</p>
          </section>
        ))}
      </div>

      <h2 style={{ fontSize: "var(--text-xl)", margin: "0 0 var(--spacing-4)" }}>Verify it yourself</h2>
      <Terminal>{`$ runvault receipt verify     # chain integrity over the whole tape
$ cargo test -p runvault-engine        # 30/30 corpus + live-proxy MITM tests
$ cargo audit                          # dependency advisories`}</Terminal>

      <p style={{ color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", marginTop: "var(--spacing-6)", fontSize: "var(--text-sm)" }}>
        Found something? See SECURITY.md in the repo for the disclosure
        process. Phase-1 claims are limited to what CI measures — no uptime
        SLA, no compliance certification, no managed-service guarantees yet.
      </p>
    </div>
  );
}
