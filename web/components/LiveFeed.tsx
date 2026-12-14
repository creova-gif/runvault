"use client";

import { useEffect, useState } from "react";
import type { TapeEntry } from "@/lib/types";
import { ACTION_VERDICT, fmtTime } from "@/lib/verdict";

function ReceiptRow({ e }: { e: TapeEntry }) {
  const v = ACTION_VERDICT[e.action] ?? ACTION_VERDICT.allow;
  return (
    <div
      style={{
        display: "grid",
        gridTemplateColumns: "64px 90px 90px 1fr 180px 110px",
        gap: "var(--spacing-4)",
        alignItems: "center",
        padding: "var(--spacing-2) var(--spacing-4)",
        borderBottom: "1px solid var(--color-border)",
        fontFamily: "var(--font-mono)",
        fontSize: "var(--text-sm)",
      }}
    >
      <span style={{ color: "var(--color-text-faint)" }}>{String(e.seq).padStart(4, "0")}</span>
      <span style={{ display: "inline-flex", alignItems: "center", gap: 6, color: v.color, fontWeight: 600 }}>
        <span aria-hidden>{v.icon}</span>
        {v.label}
      </span>
      <span style={{ color: "var(--color-text-muted)" }}>
        {e.method} {e.origin}
      </span>
      <span style={{ color: "var(--color-text-faint)", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
        {e.path}
        {e.scope ? <span style={{ color: "var(--color-info)" }}> · {e.scope}</span> : null}
        {e.redactions > 0 ? <span style={{ color: "var(--color-warning)" }}> · {e.redactions} redacted</span> : null}
      </span>
      <span style={{ color: "var(--color-text-muted)" }}>{fmtTime(e.ts)}</span>
      <span style={{ color: "var(--color-text-faint)", textAlign: "right" }}>
        {e.bytes_in}/{e.bytes_out}B
      </span>
    </div>
  );
}

export function LiveFeed() {
  const [entries, setEntries] = useState<TapeEntry[] | null>(null);
  const [missing, setMissing] = useState(false);
  const [offline, setOffline] = useState(false);

  useEffect(() => {
    let stop = false;
    async function poll() {
      try {
        const r = await fetch("/api/tape", { cache: "no-store" });
        const j = await r.json();
        if (!stop) {
          setEntries([...j.entries].reverse());
          setMissing(!!j.missing);
          setOffline(false);
        }
      } catch {
        if (!stop) setOffline(true);
      }
    }
    poll();
    const t = setInterval(poll, 2000);
    return () => {
      stop = true;
      clearInterval(t);
    };
  }, []);

  return (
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
          gridTemplateColumns: "64px 90px 90px 1fr 180px 110px",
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
        <span>seq</span><span>verdict</span><span>request</span><span>path / scope</span><span>time</span><span style={{ textAlign: "right" }}>bytes in/out</span>
      </div>
      {offline ? (
        <div
          role="status"
          style={{
            padding: "var(--spacing-2) var(--spacing-4)",
            borderBottom: "1px solid var(--color-border)",
            fontFamily: "var(--font-mono)",
            fontSize: "var(--text-xs)",
            color: "var(--color-warning)",
          }}
        >
          ● offline — retrying… (showing last known tape)
        </div>
      ) : null}
      <div aria-live="polite">
        {entries === null ? (
          <div style={{ padding: "var(--spacing-8)", color: "var(--color-text-muted)", fontSize: "var(--text-sm)" }}>
            Loading tape…
          </div>
        ) : entries.length === 0 ? (
          <div style={{ padding: "var(--spacing-8)", color: "var(--color-text-muted)", fontSize: "var(--text-sm)" }}>
            {missing
              ? "No tape found — start the broker with `runvault proxy` to see live egress."
              : "Tape is empty — no brokered requests recorded yet."}
          </div>
        ) : (
          entries.map((e) => <ReceiptRow key={e.entry_hash ?? e.seq} e={e} />)
        )}
      </div>
    </div>
  );
}
