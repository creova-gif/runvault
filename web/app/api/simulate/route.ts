import { NextResponse } from "next/server";
import {
  evaluatePolicy,
  loadPolicy,
  matchingScope,
  originOf,
  type EgressRequest,
} from "@/lib/policy";

// Mirrors `runvault simulate` — dry-run a request against the policy.
export async function POST(req: Request) {
  let body: { method?: string; url?: string };
  try {
    body = await req.json();
  } catch {
    return NextResponse.json({ error: "invalid JSON body" }, { status: 400 });
  }
  const method = (body.method ?? "GET").toUpperCase();
  const url = body.url ?? "";
  if (!url) {
    return NextResponse.json({ error: "url is required" }, { status: 400 });
  }

  const { policy, path } = await loadPolicy();
  if (!policy) {
    return NextResponse.json(
      { error: "no policy file found", searched: path },
      { status: 404 }
    );
  }

  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch {
    return NextResponse.json({ error: `cannot parse url: ${url}` }, { status: 400 });
  }
  const scheme = parsed.protocol.replace(":", "") || "https";
  const host = parsed.hostname;
  const port = parsed.port
    ? Number(parsed.port)
    : scheme === "https"
      ? 443
      : 80;
  const pathAndQuery = parsed.pathname + parsed.search || "/";
  const origin = originOf(scheme, host, port);
  const egress: EgressRequest = {
    method,
    scheme,
    host,
    port,
    origin,
    path: pathAndQuery,
  };
  const verdict = evaluatePolicy(policy, egress, false);
  const scope = matchingScope(policy, egress)?.name ?? null;

  return NextResponse.json({
    request: `${method} ${url}`,
    origin,
    verdict,
    scope: scope ? `vault://${scope}` : null,
    policyPath: path,
  });
}
