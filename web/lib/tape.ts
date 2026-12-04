import { readFile } from "fs/promises";
import { homedir } from "os";
import { join } from "path";
import type { TapeEntry } from "./types";

export function tapePath(): string {
  return process.env.RUNVAULT_TAPE ?? join(homedir(), ".runvault", "tape.jsonl");
}

/** Read the broker tape (~/.runvault/tape.jsonl) — same source of truth as
 * `runvault logs`. Returns entries in file order (seq ascending). */
export async function readTape(): Promise<{
  entries: TapeEntry[];
  tapePath: string;
  missing: boolean;
}> {
  const path = tapePath();
  let text: string;
  try {
    text = await readFile(path, "utf8");
  } catch {
    return { entries: [], tapePath: path, missing: true };
  }
  const entries = text
    .split("\n")
    .filter(Boolean)
    .map((l) => {
      try {
        return JSON.parse(l) as TapeEntry;
      } catch {
        return null;
      }
    })
    .filter((e): e is TapeEntry => e !== null);
  return { entries, tapePath: path, missing: false };
}
