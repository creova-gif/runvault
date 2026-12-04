import { AppShell } from "@/components/AppShell";
import { loadPolicy } from "@/lib/policy";

export const dynamic = "force-dynamic";

export default async function ScopesPage() {
  const { policy, path } = await loadPolicy();
  const scopes = policy?.scopes ?? [];

  return (
    <AppShell title="Scopes" meta={path ?? "no policy file found"}>
      {scopes.length === 0 ? (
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
          No credential scopes configured.{" "}
          {policy
            ? "Add scopes to policy.yaml — see policy.example.yaml."
            : "No policy file found — see /policy."}
        </div>
      ) : (
        <div
          style={{
            display: "grid",
            gridTemplateColumns: "repeat(auto-fill, minmax(340px, 1fr))",
            gap: "var(--spacing-4)",
          }}
        >
          {scopes.map((s) => (
            <div
              key={s.name}
              style={{
                background: "var(--color-surface)",
                border: "1px solid var(--color-border)",
                borderRadius: "var(--radius-lg)",
                padding: "var(--spacing-4)",
              }}
            >
              <div
                className="mono"
                style={{
                  fontSize: "var(--text-base)",
                  fontWeight: 700,
                  color: "var(--color-accent)",
                  marginBottom: "var(--spacing-3)",
                }}
              >
                vault://{s.name}
              </div>
              <div style={{ display: "flex", flexDirection: "column", gap: "var(--spacing-1)" }}>
                <div style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)", textTransform: "uppercase", letterSpacing: "var(--tracking-wide)" }}>
                  authorized origins
                </div>
                {s.origins.map((o) => (
                  <div key={o} className="mono" style={{ fontSize: "var(--text-sm)", color: "var(--color-text-muted)", paddingLeft: "var(--spacing-2)" }}>
                    → {o}
                  </div>
                ))}
                <div style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)", textTransform: "uppercase", letterSpacing: "var(--tracking-wide)", marginTop: "var(--spacing-2)" }}>
                  injection
                </div>
                <div className="mono" style={{ fontSize: "var(--text-sm)", color: "var(--color-text-muted)", paddingLeft: "var(--spacing-2)" }}>
                  {s.inject_header}: {s.value_prefix ?? ""}
                  <span style={{ color: "var(--color-text-faint)" }}>[credential]</span>
                  {s.value_suffix ?? ""}
                </div>
                <div className="mono" style={{ fontSize: "var(--text-sm)", color: "var(--color-info)", paddingLeft: "var(--spacing-2)" }}>
                  vault key: {s.vault_key}
                </div>
              </div>
            </div>
          ))}
        </div>
      )}
      <div style={{ marginTop: "var(--spacing-4)", fontSize: "var(--text-xs)", color: "var(--color-text-faint)" }}>
        Scopes bind credentials to origins (host+scheme). The agent never sees the
        secret — the broker injects it only on exact origin match. Manage vault
        keys with <code>runvault vault set &lt;key&gt;</code>.
      </div>
    </AppShell>
  );
}
