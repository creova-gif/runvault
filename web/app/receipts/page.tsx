import Link from "next/link";
import { AppShell } from "@/components/AppShell";
import { readTape } from "@/lib/tape";
import { ACTION_VERDICT, fmtTime } from "@/lib/verdict";
import { verifyEntry } from "@/lib/verify";

export const dynamic = "force-dynamic";

export default async function ReceiptsPage() {
  const { entries, tapePath, missing } = await readTape();
  const rows = [...entries].reverse();

  return (
    <AppShell title="Receipts" meta={`tape: ${tapePath}`}>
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
            gridTemplateColumns: "64px 90px 90px 1fr 180px 110px 90px",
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
          <span>seq</span>
          <span>verdict</span>
          <span>request</span>
          <span>path / scope</span>
          <span>time</span>
          <span style={{ textAlign: "right" }}>bytes in/out</span>
          <span>hash</span>
        </div>
        {rows.length === 0 ? (
          <div style={{ padding: "var(--spacing-8)", color: "var(--color-text-muted)", fontSize: "var(--text-sm)" }}>
            {missing
              ? "No tape found — start the broker with `runvault proxy` to record receipts."
              : "Tape is empty — no brokered requests recorded yet."}
          </div>
        ) : (
          rows.map((e) => {
            const v = ACTION_VERDICT[e.action] ?? ACTION_VERDICT.allow;
            const ok = verifyEntry(e);
            return (
              <Link
                key={e.entry_hash}
                href={`/receipts/${e.seq}`}
                style={{
                  display: "grid",
                  gridTemplateColumns: "64px 90px 90px 1fr 180px 110px 90px",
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
                <span
                  title={ok ? "entry_hash verified" : "HASH MISMATCH — possible tamper"}
                  style={{ color: ok ? "var(--color-success)" : "var(--color-danger)", fontSize: "var(--text-xs)" }}
                >
                  {ok ? "✓ sealed" : "✕ tampered"}
                </span>
              </Link>
            );
          })
        )}
      </div>
    </AppShell>
  );
}
