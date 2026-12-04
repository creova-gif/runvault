import { NextResponse } from "next/server";
import { readTape } from "@/lib/tape";

// Same tape as `runvault logs` — last 200 entries for the live feed.
export async function GET() {
  const { entries, tapePath, missing } = await readTape();
  return NextResponse.json({
    entries: entries.slice(-200),
    tapePath,
    missing,
  });
}
