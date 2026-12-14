import Link from "next/link";
import { Terminal } from "@/components/site/Terminal";

const EVIDENCE = [
  {
    title: "30-vector exfil corpus — 100% blocked",
    body: "Origin-confusion, credential smuggling, and encoding bypass attempts (raw, JSON, URL, base64, hex, chunked) are tested on every commit in CI.",
  },
  {
    title: "Hash-chained receipts",
    body: "Every brokered or denied request produces a SHA-256-chained receipt. Verify the tape offline with runvault receipt verify.",
  },
  {
    title: "Measured, not claimed",
    body: "Snapshot p50 ~6ms, rollback p50 ~5.9ms, proxy overhead ~2.6ms median — numbers from CI runs, published in the repo.",
  },
];

export default function HomePage() {
  return (
    <div style={{ maxWidth: "var(--container-app)", margin: "0 auto", padding: "0 var(--spacing-6)" }}>
      {/* Hero */}
      <section style={{ padding: "var(--spacing-20) 0 var(--spacing-16)", maxWidth: 820 }}>
        <div
          className="mono"
          style={{
            fontSize: "var(--text-xs)",
            color: "var(--color-text-faint)",
            textTransform: "uppercase",
            letterSpacing: "var(--tracking-wide)",
            marginBottom: "var(--spacing-4)",
          }}
        >
          local-first egress broker for AI agents
        </div>
        <h1
          style={{
            fontSize: "var(--text-5xl)",
            lineHeight: "var(--leading-tight)",
            letterSpacing: "var(--tracking-tight)",
            fontWeight: "var(--font-weight-bold)",
            margin: "0 0 var(--spacing-6)",
          }}
        >
          Agents get credentials.
          <br />
          Secrets stay in the vault.
        </h1>
        <p
          style={{
            fontSize: "var(--text-xl)",
            lineHeight: "var(--leading-relaxed)",
            color: "var(--color-text-muted)",
            margin: "0 0 var(--spacing-8)",
            maxWidth: 640,
          }}
        >
          RunVault is a zero-secret egress proxy. Your agent runs untrusted code;
          the broker injects credentials only for origins your policy allows —
          and records every decision on a tamper-evident receipt tape.
        </p>
        <div style={{ display: "flex", gap: "var(--spacing-4)", alignItems: "center", flexWrap: "wrap" }}>
          <Link
            href="/docs"
            style={{
              background: "var(--color-ink-950)",
              color: "var(--color-paper)",
              borderRadius: "var(--radius-md)",
              padding: "var(--spacing-3) var(--spacing-6)",
              fontWeight: 600,
              fontSize: "var(--text-base)",
            }}
          >
            Get started
          </Link>
          <Link href="/how-it-works" style={{ fontSize: "var(--text-base)", fontWeight: 600, textDecoration: "underline", textUnderlineOffset: 4 }}>
            How it works →
          </Link>
        </div>
      </section>

      {/* Install */}
      <section style={{ marginBottom: "var(--spacing-20)" }}>
        <Terminal>{`$ git clone https://github.com/creova-gif/runvault && cd runvault
$ cargo install --path crates/runvault-cli   # private beta
$ runvault init && runvault vault init
$ runvault proxy &   # broker on 127.0.0.1:8787
$ export HTTPS_PROXY=http://127.0.0.1:8787`}</Terminal>
      </section>

      {/* Problem / broker / evidence */}
      <section
        style={{
          display: "grid",
          gridTemplateColumns: "repeat(auto-fit, minmax(280px, 1fr))",
          gap: "var(--spacing-6)",
          paddingBottom: "var(--spacing-20)",
        }}
      >
        <div>
          <h2 style={{ fontSize: "var(--text-xl)", margin: "0 0 var(--spacing-3)" }}>The problem</h2>
          <p style={{ color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: 0 }}>
            Agents need API credentials to be useful — and those credentials are
            one prompt injection away from exfiltration. Env vars, .env files,
            and baked-in tokens all leak through the same channel: the agent
            itself.
          </p>
        </div>
        <div>
          <h2 style={{ fontSize: "var(--text-xl)", margin: "0 0 var(--spacing-3)" }}>The broker</h2>
          <p style={{ color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: 0 }}>
            RunVault sits between the agent and the network. Policy binds each
            credential to exact origins; the agent only ever sees{" "}
            <code>[REDACTED]</code>. Responses are scrubbed, requests are
            receipted.
          </p>
        </div>
        <div>
          <h2 style={{ fontSize: "var(--text-xl)", margin: "0 0 var(--spacing-3)" }}>The evidence</h2>
          <p style={{ color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: 0 }}>
            Every allow, inject, and deny lands on a SHA-256 hash-chained tape
            you can verify offline. Deny-by-default scopes, agent-credential
            smuggling rejected, passthrough explicitly declared.
          </p>
        </div>
      </section>

      {/* Evidence cards */}
      <section
        style={{
          display: "grid",
          gridTemplateColumns: "repeat(auto-fit, minmax(280px, 1fr))",
          gap: "var(--spacing-6)",
          paddingBottom: "var(--spacing-20)",
        }}
      >
        {EVIDENCE.map((c) => (
          <div
            key={c.title}
            style={{
              background: "var(--color-surface)",
              border: "1px solid var(--color-border)",
              borderRadius: "var(--radius-lg)",
              padding: "var(--spacing-6)",
            }}
          >
            <h3 style={{ fontSize: "var(--text-md)", margin: "0 0 var(--spacing-3)" }}>{c.title}</h3>
            <p style={{ color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: 0, fontSize: "var(--text-sm)" }}>
              {c.body}
            </p>
          </div>
        ))}
      </section>

      {/* CTA */}
      <section
        style={{
          background: "var(--color-ink-950)",
          color: "var(--color-paper)",
          borderRadius: "var(--radius-xl)",
          padding: "var(--spacing-12)",
          textAlign: "center",
          marginBottom: "var(--spacing-12)",
        }}
      >
        <h2 style={{ fontSize: "var(--text-3xl)", margin: "0 0 var(--spacing-4)" }}>
          Put your agent on a leash that audits itself.
        </h2>
        <p style={{ color: "var(--color-ink-300)", margin: "0 0 var(--spacing-8)", fontSize: "var(--text-lg)" }}>
          Single Rust binary. No account required for the local broker.
        </p>
        <Link
          href="/docs"
          style={{
            background: "var(--color-signal)",
            color: "var(--color-ink-950)",
            borderRadius: "var(--radius-md)",
            padding: "var(--spacing-3) var(--spacing-8)",
            fontWeight: 700,
            fontSize: "var(--text-base)",
            display: "inline-block",
          }}
        >
          Install runvault
        </Link>
      </section>
    </div>
  );
}
