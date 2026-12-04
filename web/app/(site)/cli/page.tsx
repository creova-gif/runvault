import { Terminal } from "@/components/site/Terminal";

const GROUPS: { title: string; commands: { cmd: string; desc: string }[] }[] = [
  {
    title: "Setup",
    commands: [
      { cmd: "runvault init", desc: "Generate tenant CA for MITM at ~/.runvault/ca" },
      { cmd: "runvault vault init", desc: "Create the age-encrypted credential vault" },
      { cmd: "runvault vault set <key>", desc: "Store a secret (reads stdin)" },
      { cmd: "runvault vault list", desc: "List vault keys (never values)" },
      { cmd: "runvault vault get <key>", desc: "Retrieve a secret locally" },
      { cmd: "runvault vault delete <key>", desc: "Remove a secret" },
    ],
  },
  {
    title: "Broker",
    commands: [
      { cmd: "runvault proxy [--listen 127.0.0.1:8787] [--policy policy.yaml]", desc: "Start the egress broker (HTTP + CONNECT MITM)" },
      { cmd: "runvault doctor", desc: "Health checks: proxy env, CA, vault, reachability" },
      { cmd: "runvault logs [--follow] [--tail N]", desc: "Read the receipt tape" },
    ],
  },
  {
    title: "Policy & inspection",
    commands: [
      { cmd: "runvault simulate <METHOD> <URL>", desc: "Dry-run a request against policy.yaml" },
      { cmd: "runvault caps", desc: "List available vault:// scopes for agents" },
      { cmd: "runvault receipt verify", desc: "Verify hash-chain integrity of the tape" },
      { cmd: "runvault receipt tail", desc: "Stream recent receipts" },
    ],
  },
  {
    title: "Sandbox (phase 2)",
    commands: [
      { cmd: "runvault sandbox create <name>", desc: "Create an OverlayFS sandbox" },
      { cmd: "runvault sandbox exec <id> -- <cmd>", desc: "Run a command in the sandbox" },
      { cmd: "runvault sandbox snapshot|rollback <id>", desc: "O(1) filesystem snapshot / rollback (~6ms)" },
      { cmd: "runvault sandbox exec --isolate --egress", desc: "Namespaces + brokered egress env" },
    ],
  },
];

export default function CliPage() {
  return (
    <div style={{ maxWidth: "var(--container-prose)", margin: "0 auto", padding: "var(--spacing-16) var(--spacing-6)" }}>
      <div className="mono" style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)", textTransform: "uppercase", letterSpacing: "var(--tracking-wide)", marginBottom: "var(--spacing-4)" }}>
        cli reference
      </div>
      <h1 style={{ fontSize: "var(--text-4xl)", lineHeight: "var(--leading-tight)", letterSpacing: "var(--tracking-tight)", margin: "0 0 var(--spacing-6)" }}>
        Command reference
      </h1>
      <p style={{ fontSize: "var(--text-xl)", color: "var(--color-text-muted)", lineHeight: "var(--leading-relaxed)", margin: "0 0 var(--spacing-12)" }}>
        The CLI is the semantic reference — the console visualizes the same
        tape, policy, and vault. Everything here works without a web UI.
      </p>

      {GROUPS.map((g) => (
        <section key={g.title} style={{ marginBottom: "var(--spacing-12)" }}>
          <h2 style={{ fontSize: "var(--text-xl)", margin: "0 0 var(--spacing-4)" }}>{g.title}</h2>
          <div
            style={{
              background: "var(--color-surface)",
              border: "1px solid var(--color-border)",
              borderRadius: "var(--radius-lg)",
              overflow: "hidden",
            }}
          >
            {g.commands.map((c) => (
              <div
                key={c.cmd}
                style={{
                  display: "grid",
                  gridTemplateColumns: "minmax(280px, 1fr) 1fr",
                  gap: "var(--spacing-6)",
                  padding: "var(--spacing-3) var(--spacing-5)",
                  borderBottom: "1px solid var(--color-border)",
                  alignItems: "baseline",
                }}
              >
                <code className="mono" style={{ fontSize: "var(--text-sm)", color: "var(--color-text)" }}>
                  {c.cmd}
                </code>
                <span style={{ fontSize: "var(--text-sm)", color: "var(--color-text-muted)" }}>{c.desc}</span>
              </div>
            ))}
          </div>
        </section>
      ))}

      <Terminal>{`$ runvault --help        # full flag reference
$ runvault demo          # guided end-to-end walkthrough`}</Terminal>
    </div>
  );
}
