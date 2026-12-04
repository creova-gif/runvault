import Link from "next/link";
import { notFound } from "next/navigation";
import type { ReactNode } from "react";
import { AppShell } from "@/components/AppShell";
import { readTape } from "@/lib/tape";
import { ACTION_VERDICT, fmtTime } from "@/lib/verdict";
import { chainLinks, verifyEntry } from "@/lib/verify";
import type { TapeEntry } from "@/lib/types";

export const dynamic = "force-dynamic";

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div style={{ display: "flex", gap: "var(--spacing-3)", padding: "var(--spacing-1) 0" }}>
      <span style={{ width: 140, flexShrink: 0, color: "var(--color-text-faint)", fontSize: "var(--text-sm)" }}>
        {label}
      </span>
      <span className="mono" style={{ fontSize: "var(--text-sm)", wordBreak: "break-all" }}>
        {children}
      </span>
    </div>
  );
}

function ChainNode({
  label,
  entry,
  linkOk,
  href,
}: {
  label: string;
  entry: TapeEntry | null;
  linkOk: boolean | null;
  href?: string;
}) {
  return (
    <div
      style={{
        flex: 1,
        border: "1px solid var(--color-border)",
        borderRadius: "var(--radius-md)",
        padding: "var(--spacing-3)",
        background: "var(--color-surface)",
      }}
    >
      <div style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)", textTransform: "uppercase", letterSpacing: "var(--tracking-wide)", marginBottom: "var(--spacing-2)" }}>
        {label}
      </div>
      {entry ? (
        <>
          <div className="mono" style={{ fontSize: "var(--text-xs)", color: "var(--color-text-muted)", marginBottom: 4 }}>
            seq {String(entry.seq).padStart(4, "0")} · {entry.method} {entry.origin}
          </div>
          {href ? (
            <Link href={href} style={{ fontSize: "var(--text-xs)", color: "var(--color-info)" }}>
              view receipt →
            </Link>
          ) : null}
          {linkOk !== null ? (
            <div style={{ marginTop: "var(--spacing-2)", fontSize: "var(--text-xs)", color: linkOk ? "var(--color-success)" : "var(--color-danger)" }}>
              {linkOk ? "✓ chain link intact" : "✕ chain link broken"}
            </div>
          ) : null}
        </>
      ) : (
        <div style={{ fontSize: "var(--text-xs)", color: "var(--color-text-faint)" }}>—</div>
      )}
    </div>
  );
}

export default async function ReceiptDetailPage({
  params,
}: {
  params: Promise<{ seq: string }>;
}) {
  const { seq } = await params;
  const { entries } = await readTape();
  const entry = entries.find((e) => e.seq === Number(seq));
  if (!entry) notFound();

  const idx = entries.indexOf(entry);
  const prev = idx > 0 ? entries[idx - 1] : null;
  const next = idx < entries.length - 1 ? entries[idx + 1] : null;
  const sealed = verifyEntry(entry);
  const v = ACTION_VERDICT[entry.action] ?? ACTION_VERDICT.allow;

  return (
    <AppShell title={`Receipt #${String(entry.seq).padStart(4, "0")}`} meta={entry.ts}>
      <div style={{ display: "flex", flexDirection: "column", gap: "var(--spacing-4)", maxWidth: 880 }}>
        {/* Verdict header */}
        <div
          style={{
            display: "flex",
            alignItems: "center",
            gap: "var(--spacing-3)",
            padding: "var(--spacing-4)",
            background: "var(--color-surface)",
            border: "1px solid var(--color-border)",
            borderRadius: "var(--radius-lg)",
          }}
        >
          <span style={{ display: "inline-flex", alignItems: "center", gap: 8, color: v.color, fontWeight: 700, fontSize: "var(--text-lg)" }}>
            <span aria-hidden>{v.icon}</span>
            {v.label}
          </span>
          <span className="mono" style={{ color: "var(--color-text-muted)", fontSize: "var(--text-sm)" }}>
            {entry.method} {entry.origin}
            {entry.path}
          </span>
          <span
            style={{
              marginLeft: "auto",
              fontSize: "var(--text-xs)",
              color: sealed ? "var(--color-success)" : "var(--color-danger)",
            }}
          >
            {sealed ? "✓ entry_hash verified" : "✕ entry_hash MISMATCH"}
          </span>
        </div>

        {/* Fields */}
        <div
          style={{
            background: "var(--color-surface)",
            border: "1px solid var(--color-border)",
            borderRadius: "var(--radius-lg)",
            padding: "var(--spacing-4) var(--spacing-5)",
          }}
        >
          <Field label="timestamp">{entry.ts}</Field>
          <Field label="action">{entry.action}</Field>
          <Field label="method">{entry.method}</Field>
          <Field label="origin">{entry.origin}</Field>
          <Field label="path">{entry.path}</Field>
          <Field label="scope">{entry.scope ?? "—"}</Field>
          <Field label="status">{entry.status}</Field>
          <Field label="bytes out / in">{entry.bytes_out} / {entry.bytes_in}</Field>
          <Field label="redactions">{entry.redactions}</Field>
          {entry.deny_reason ? <Field label="deny reason">{entry.deny_reason}</Field> : null}
          <Field label="prev_hash">{entry.prev_hash}</Field>
          <Field label="entry_hash">{entry.entry_hash}</Field>
        </div>

        {/* Chain proof */}
        <div>
          <div style={{ fontSize: "var(--text-sm)", color: "var(--color-text-muted)", marginBottom: "var(--spacing-2)" }}>
            Hash-chain proof — each receipt commits to its predecessor.
          </div>
          <div style={{ display: "flex", gap: "var(--spacing-3)" }}>
            <ChainNode
              label="prev"
              entry={prev}
              linkOk={prev ? prev.entry_hash === entry.prev_hash : null}
              href={prev ? `/receipts/${prev.seq}` : undefined}
            />
            <ChainNode label={`seq ${entry.seq}`} entry={entry} linkOk={null} />
            <ChainNode
              label="next"
              entry={next}
              linkOk={next ? entry.entry_hash === next.prev_hash : null}
              href={next ? `/receipts/${next.seq}` : undefined}
            />
          </div>
          <div style={{ marginTop: "var(--spacing-3)", fontSize: "var(--text-xs)", color: "var(--color-text-faint)" }}>
            Verify offline: <code>runvault receipt verify</code>
          </div>
        </div>
      </div>
    </AppShell>
  );
}
