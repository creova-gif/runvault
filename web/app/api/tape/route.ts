import { NextResponse } from "next/server";
import { readFile } from "fs/promises";
import { homedir } from "os";
import { join } from "path";

// Reads the local broker tape (~/.runvault/tape.jsonl) — same source of
// truth as `runvault logs`. Verdict mapping mirrors receipts::Action.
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

export async function GET() {
  const tapePath =
    process.env.RUNVAULT_TAPE ?? join(homedir(), ".runvault", "tape.jsonl");
  let text: string;
  try {
    text = await readFile(tapePath, "utf8");
  } catch {
    return NextResponse.json({ entries: [], tapePath, missing: true });
  }
  const entries: TapeEntry[] = text
    .split("\n")
    .filter(Boolean)
    .map((l) => {
      try {
        return JSON.parse(l) as TapeEntry;
      } catch {
        return null;
      }
    })
    .filter((e): e is TapeEntry => e !== null)
    .slice(-200);
  return NextResponse.json({ entries, tapePath });
}
