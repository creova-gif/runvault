import type { TapeEntry } from "./types";

// Verdict contract (DESIGN_SYSTEM.md): color + icon + label, never color alone.
// Tape action mapping: inject -> allow (credential brokered), allow -> passthrough,
// deny -> deny.
export const ACTION_VERDICT: Record<
  TapeEntry["action"],
  { label: string; color: string; icon: string }
> = {
  inject: { label: "INJECT", color: "var(--color-success)", icon: "✓" },
  allow: { label: "PASS", color: "var(--color-passthrough)", icon: "→" },
  deny: { label: "DENY", color: "var(--color-danger)", icon: "✕" },
};

export function fmtTime(ts: string) {
  const d = new Date(ts);
  return (
    d.toLocaleTimeString("en-GB", { hour12: false }) +
    "." +
    String(d.getMilliseconds()).padStart(3, "0")
  );
}
