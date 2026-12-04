import { AppShell } from "@/components/AppShell";
import { loadPolicy } from "@/lib/policy";

export const dynamic = "force-dynamic";

const VERDICT_STYLE: Record<string, { label: string; color: string; icon: string }> = {
  inject: { label: "INJECT", color: "var(--color-success)", icon: "✓" },
  passthrough: { label: "PASS", color: "var(--color-passthrough)", icon: "→" },
  deny: { label: "DENY", color: "var(--color-danger)", icon: "✕" },
};

export default async function PolicyPage() {
  const { policy, path } = await loadPolicy();

  return (
    <AppShell title="Policy" meta={path ?? "no policy file found"}>
      {!policy ? (
        <div
          style={{
            background: "var(--color-surface)",
            border: "1px solid var(--color-border)",
            borderRadius: "var(--radius-lg)",
            padding: "var(--spacing-8)",
            color: "var(--color-text-muted)",
            fontSize: "var(--text-sm)",
          }}
        >
          No policy file found. The broker reads <code>policy.yaml</code> from the
          working directory (or <code>~/.runvault/policy.yaml</code>, or{" "}
          <code>RUNVAULT_POLICY</code>). See{" "}
          <code>policy.example.yaml</code> in the repo for the schema.
        </div>
      ) : (
        <div style={{ display: "flex", flexDirection: "column", gap: "var(--spacing-4)", maxWidth: 960 }}>
          {/* Defaults row */}
          <div
            style={{
              display: "flex",
              gap: "var(--spacing-3)",
              flexWrap: "wrap",
            }}
          >
            {[
              {
                label: "passthrough_default",
                value: policy.passthrough_default,
                verdict: policy.passthrough_default === "deny" ? "deny" : "passthrough",
              },
              {
                label: "reject_agent_credentials",
                value: policy.reject_agent_credentials ? "true" : "false",
                verdict: policy.reject_agent_credentials ? "deny" : "passthrough",
              },
              {
                label: "deny_hosts",
                value: String(policy.deny_hosts.length),
                verdict: policy.deny_hosts.length ? "deny" : "passthrough",
              },
            ].map((c) => {
              const v = VERDICT_STYLE[c.verdict];
              return (
                <div
                  key={c.label}
                  style={{
                    background: "var(--color-surface)",
                    border: "1px solid var(--color-border)",
                    borderRadius: "var(--radius-lg)",
                    padding: "var(--spacing-3) var(--spacing-4)",
                    minWidth: 220,
                  }}
                >
                  <div style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)", textTransform: "uppercase", letterSpacing: "var(--tracking-wide)" }}>
                    {c.label}
                  </div>
                  <div style={{ display: "flex", alignItems: "center", gap: 8, marginTop: 4 }}>
                    <span className="mono" style={{ fontSize: "var(--text-sm)", color: "var(--color-text)" }}>
                      {c.value}
                    </span>
                    <span style={{ display: "inline-flex", alignItems: "center", gap: 4, color: v.color, fontSize: "var(--text-xs)", fontWeight: 600 }}>
                      <span aria-hidden>{v.icon}</span>
                      {v.label}
                    </span>
                  </div>
                </div>
              );
            })}
          </div>

          {/* deny_hosts list */}
          {policy.deny_hosts.length > 0 ? (
            <div
              style={{
                background: "var(--color-surface)",
                border: "1px solid var(--color-border)",
                borderRadius: "var(--radius-lg)",
                padding: "var(--spacing-4)",
              }}
            >
              <div style={{ fontSize: "var(--text-sm)", color: "var(--color-text-muted)", marginBottom: "var(--spacing-2)" }}>
                deny_hosts — never reachable, even via passthrough
              </div>
              {policy.deny_hosts.map((h) => (
                <div key={h} className="mono" style={{ fontSize: "var(--text-sm)", color: "var(--color-danger)", padding: "2px 0" }}>
                  ✕ {h}
                </div>
              ))}
            </div>
          ) : null}

          {/* Scopes table */}
          <div
            style={{
              background: "var(--color-surface)",
              border: "1px solid var(--color-border)",
              borderRadius: "var(--radius-lg)",
              overflow: "hidden",
            }}
          >
            <div
              style={{
                display: "grid",
                gridTemplateColumns: "180px 1fr 160px 200px",
                gap: "var(--spacing-4)",
                padding: "var(--spacing-2) var(--spacing-4)",
                borderBottom: "1px solid var(--color-border-strong)",
                fontFamily: "var(--font-mono)",
                fontSize: "var(--text-xs)",
                color: "var(--color-text-faint)",
                textTransform: "uppercase",
                letterSpacing: "var(--tracking-wide)",
              }}
            >
              <span>scope</span>
              <span>origins</span>
              <span>inject header</span>
              <span>vault key</span>
            </div>
            {policy.scopes.length === 0 ? (
              <div style={{ padding: "var(--spacing-6)", color: "var(--color-text-muted)", fontSize: "var(--text-sm)" }}>
                No credential scopes configured — all traffic is passthrough/deny only.
              </div>
            ) : (
              policy.scopes.map((s) => (
                <div
                  key={s.name}
                  style={{
                    display: "grid",
                    gridTemplateColumns: "180px 1fr 160px 200px",
                    gap: "var(--spacing-4)",
                    alignItems: "center",
                    padding: "var(--spacing-2) var(--spacing-4)",
                    borderBottom: "1px solid var(--color-border)",
                    fontFamily: "var(--font-mono)",
                    fontSize: "var(--text-sm)",
                  }}
                >
                  <span style={{ color: "var(--color-accent)" }}>vault://{s.name}</span>
                  <span style={{ color: "var(--color-text-muted)", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                    {s.origins.join(", ")}
                  </span>
                  <span style={{ color: "var(--color-text-faint)" }}>{s.inject_header}</span>
                  <span style={{ color: "var(--color-info)" }}>{s.vault_key}</span>
                </div>
              ))
            )}
          </div>
        </div>
      )}
    </AppShell>
  );
}
