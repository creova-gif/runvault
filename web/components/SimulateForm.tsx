"use client";

import { useState, type FormEvent } from "react";

interface SimResult {
  request: string;
  origin: string;
  verdict: "passthrough" | "inject" | "deny";
  scope: string | null;
  policyPath: string | null;
}

const VERDICT_META: Record<string, { label: string; color: string; icon: string }> = {
  inject: { label: "INJECT", color: "var(--color-success)", icon: "✓" },
  passthrough: { label: "PASS", color: "var(--color-passthrough)", icon: "→" },
  deny: { label: "DENY", color: "var(--color-danger)", icon: "✕" },
};

export function SimulateForm() {
  const [method, setMethod] = useState("GET");
  const [url, setUrl] = useState("https://api.github.com/repos");
  const [result, setResult] = useState<SimResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function run(e: FormEvent) {
    e.preventDefault();
    setBusy(true);
    setError(null);
    try {
      const r = await fetch("/api/simulate", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ method, url }),
      });
      const j = await r.json();
      if (!r.ok) {
        setError(j.error ?? `HTTP ${r.status}`);
        setResult(null);
      } else {
        setResult(j);
      }
    } catch {
      setError("request failed");
    } finally {
      setBusy(false);
    }
  }

  const v = result ? VERDICT_META[result.verdict] : null;

  return (
    <div style={{ maxWidth: 720, display: "flex", flexDirection: "column", gap: "var(--spacing-4)" }}>
      <form
        onSubmit={run}
        style={{
          display: "flex",
          gap: "var(--spacing-3)",
          background: "var(--color-surface)",
          border: "1px solid var(--color-border)",
          borderRadius: "var(--radius-lg)",
          padding: "var(--spacing-4)",
        }}
      >
        <select
          value={method}
          onChange={(e) => setMethod(e.target.value)}
          aria-label="HTTP method"
          style={{
            background: "var(--color-bg)",
            color: "var(--color-text)",
            border: "1px solid var(--color-border)",
            borderRadius: "var(--radius-md)",
            padding: "var(--spacing-2) var(--spacing-3)",
            fontFamily: "var(--font-mono)",
            fontSize: "var(--text-sm)",
          }}
        >
          {["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD"].map((m) => (
            <option key={m} value={m}>{m}</option>
          ))}
        </select>
        <input
          value={url}
          onChange={(e) => setUrl(e.target.value)}
          placeholder="https://api.example.com/path"
          aria-label="URL"
          className="mono"
          style={{
            flex: 1,
            background: "var(--color-bg)",
            color: "var(--color-text)",
            border: "1px solid var(--color-border)",
            borderRadius: "var(--radius-md)",
            padding: "var(--spacing-2) var(--spacing-3)",
            fontSize: "var(--text-sm)",
          }}
        />
        <button
          type="submit"
          disabled={busy}
          style={{
            background: "var(--color-accent)",
            color: "var(--color-bg)",
            border: "none",
            borderRadius: "var(--radius-md)",
            padding: "var(--spacing-2) var(--spacing-5)",
            fontWeight: 600,
            fontSize: "var(--text-sm)",
            cursor: busy ? "wait" : "pointer",
          }}
        >
          {busy ? "…" : "Simulate"}
        </button>
      </form>

      {error ? (
        <div style={{ color: "var(--color-danger)", fontSize: "var(--text-sm)" }}>{error}</div>
      ) : null}

      {result && v ? (
        <div
          role="status"
          style={{
            background: "var(--color-surface)",
            border: "1px solid var(--color-border)",
            borderLeft: `3px solid ${v.color}`,
            borderRadius: "var(--radius-lg)",
            padding: "var(--spacing-4)",
            fontFamily: "var(--font-mono)",
            fontSize: "var(--text-sm)",
          }}
        >
          <div style={{ color: "var(--color-text-faint)", marginBottom: "var(--spacing-2)" }}>
            {result.request}
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: "var(--spacing-4)", flexWrap: "wrap" }}>
            <span style={{ display: "inline-flex", alignItems: "center", gap: 8, color: v.color, fontWeight: 700, fontSize: "var(--text-base)" }}>
              <span aria-hidden>{v.icon}</span>
              {v.label}
            </span>
            <span style={{ color: "var(--color-text-muted)" }}>origin: {result.origin}</span>
            {result.scope ? (
              <span style={{ color: "var(--color-info)" }}>scope: {result.scope}</span>
            ) : null}
          </div>
          {result.policyPath ? (
            <div style={{ marginTop: "var(--spacing-2)", color: "var(--color-text-faint)", fontSize: "var(--text-xs)" }}>
              evaluated against {result.policyPath}
            </div>
          ) : null}
        </div>
      ) : null}

      <div style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)" }}>
        Dry-run only — mirrors <code>runvault simulate</code>. No request is sent.
        Verdicts: INJECT = credential scope matches origin, PASS = forwarded
        without credentials, DENY = blocked.
      </div>
    </div>
  );
}
