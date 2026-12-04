export type Verdict = "allow" | "warn" | "deny" | "passthrough" | "info";

// Mirrors receipts::EgressReceipt on the tape (see api/tape route).
export interface TapeEntry {
  seq: number;
  ts: string;
  action: "allow" | "deny" | "inject";
  method: string;
  origin: string;
  path: string;
  scope: string | null;
  status: number;
  bytes_out: number;
  bytes_in: number;
  redactions: number;
  deny_reason: string | null;
  prev_hash: string;
  entry_hash: string;
}

export interface Receipt {
  seq: number;
  ts: string;
  action: string;
  verdict: Verdict;
  method: string;
  origin: string;
  path: string;
  scope?: string | null;
  agent?: string | null;
  prev_hash?: string;
  hash?: string;
}

export const VERDICT_META: Record<Verdict, { label: string; color: string; icon: string }> = {
  allow: { label: "ALLOW", color: "var(--color-success)", icon: "✓" },
  warn: { label: "WARN", color: "var(--color-warning)", icon: "!" },
  deny: { label: "DENY", color: "var(--color-danger)", icon: "✕" },
  passthrough: { label: "PASS", color: "var(--color-passthrough)", icon: "→" },
  info: { label: "INFO", color: "var(--color-info)", icon: "i" },
};
