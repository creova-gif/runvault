import Link from "next/link";
import { Terminal } from "@/components/site/Terminal";

const STEPS = [
  {
    title: "Install the binary",
    body: "Private beta: clone the repo and build the single static Rust binary. A public install script ships with the open-core release.",
    cmd: "git clone https://github.com/creova-gif/runvault && cd runvault && cargo install --path crates/runvault-cli",
  },
  {
    title: "Initialize broker state",
    body: "Creates the tenant CA and the encrypted credential vault under ~/.runvault.",
    cmd: "runvault init && runvault vault init",
  },
  {
    title: "Store a credential",
    body: "Secrets are age-encrypted at rest (post-quantum hybrid identities). The agent never sees them.",
    cmd: "runvault vault set github_ro_token",
  },
  {
    title: "Write a policy",
    body: "Bind vault:// scopes to origins. Copy the example and edit.",
    cmd: "cp policy.example.yaml policy.yaml",
  },
  {
    title: "Start the broker",
    body: "Forward proxy + CONNECT MITM on 127.0.0.1:8787. For sandbox --netns egress, bind non-loopback instead: runvault proxy --listen 0.0.0.0:8787 (the veth firewall still restricts the sandbox to the proxy port).",
    cmd: "runvault proxy --policy policy.yaml",
  },
  {
    title: "Point your agent at it",
    body: "Standard proxy env vars — works with curl, Python requests, Node, most agent HTTP stacks.",
    cmd: "export HTTPS_PROXY=http://127.0.0.1:8787",
  },
  {
    title: "Verify your posture",
    body: "Health checks + live tape + simulate before you trust it.",
    cmd: "runvault doctor && runvault simulate GET https://api.github.com",
  },
];

export default function DocsPage() {
  return (
    <div style={{ maxWidth: "var(--container-prose)", margin: "0 auto", padding: "var(--spacing-16) var(--spacing-6)" }}>
      <div className="mono" style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)", textTransform: "uppercase", letterSpacing: "var(--tracking-wide)", marginBottom: "var(--spacing-4)" }}>
        docs
      </div>
      <h1 style={{ fontSize: "var(--text-4xl)", lineHeight: "var(--leading-tight)", letterSpacing: "var(--tracking-tight)", margin: "0 0 var(--spacing-6)" }}>
        Quickstart
      </h1>
      <p style={{ fontSize: "var(--text-xl)", color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: "0 0 var(--spacing-12)" }}>
        From zero to a brokered, receipted first request in about two minutes.
      </p>

      <div style={{ display: "flex", flexDirection: "column", gap: "var(--spacing-10)" }}>
        {STEPS.map((s, i) => (
          <section key={s.title}>
            <div style={{ display: "flex", gap: "var(--spacing-4)", alignItems: "baseline", marginBottom: "var(--spacing-3)" }}>
              <span className="mono" style={{ fontSize: "var(--text-sm)", color: "var(--color-text-faint)" }}>
                {String(i + 1).padStart(2, "0")}
              </span>
              <h2 style={{ fontSize: "var(--text-xl)", margin: 0 }}>{s.title}</h2>
            </div>
            <p style={{ color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: "0 0 var(--spacing-3)" }}>
              {s.body}
            </p>
            <Terminal>{s.cmd}</Terminal>
          </section>
        ))}
      </div>

      <div style={{ marginTop: "var(--spacing-12)", display: "flex", gap: "var(--spacing-6)", flexWrap: "wrap" }}>
        <Link href="/cli" style={{ fontWeight: 600, textDecoration: "underline", textUnderlineOffset: 4 }}>
          Full CLI reference →
        </Link>
        <Link href="/security" style={{ fontWeight: 600, textDecoration: "underline", textUnderlineOffset: 4 }}>
          Security model →
        </Link>
        <Link href="https://github.com/creova-gif/runvault/blob/main/docs" style={{ fontWeight: 600, textDecoration: "underline", textUnderlineOffset: 4 }}>
          Repo docs →
        </Link>
      </div>
    </div>
  );
}
