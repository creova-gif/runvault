import { createHash } from "crypto";
import type { TapeEntry } from "@/lib/types";

// Mirrors receipts.rs hash_input(): seq u64 LE + ts + serde_json(action)
// + method + origin + path + scope + status u16 LE + bytes_out u64 LE +
// bytes_in u64 LE + redactions u32 LE + deny_reason + prev_hash -> sha256 hex.
export function hashInput(e: TapeEntry): Buffer {
  const parts: Buffer[] = [];
  const seq = Buffer.alloc(8);
  seq.writeBigUInt64LE(BigInt(e.seq));
  parts.push(seq);
  parts.push(Buffer.from(e.ts, "utf8"));
  parts.push(Buffer.from(JSON.stringify(e.action), "utf8")); // serde_json string
  parts.push(Buffer.from(e.method, "utf8"));
  parts.push(Buffer.from(e.origin, "utf8"));
  parts.push(Buffer.from(e.path, "utf8"));
  parts.push(Buffer.from(e.scope ?? "", "utf8"));
  const status = Buffer.alloc(2);
  status.writeUInt16LE(e.status);
  parts.push(status);
  const bo = Buffer.alloc(8);
  bo.writeBigUInt64LE(BigInt(e.bytes_out));
  parts.push(bo);
  const bi = Buffer.alloc(8);
  bi.writeBigUInt64LE(BigInt(e.bytes_in));
  parts.push(bi);
  const red = Buffer.alloc(4);
  red.writeUInt32LE(e.redactions);
  parts.push(red);
  parts.push(Buffer.from(e.deny_reason ?? "", "utf8"));
  parts.push(Buffer.from(e.prev_hash, "utf8"));
  return Buffer.concat(parts);
}

export function verifyEntry(e: TapeEntry): boolean {
  return createHash("sha256").update(hashInput(e)).digest("hex") === e.entry_hash;
}

/** True when `next` chains to `prev` (prev.entry_hash == next.prev_hash). */
export function chainLinks(prev: TapeEntry, next: TapeEntry): boolean {
  return prev.entry_hash === next.prev_hash;
}
