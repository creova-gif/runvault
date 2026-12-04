import { readFile } from "fs/promises";
import { existsSync } from "fs";
import { homedir } from "os";
import { join } from "path";
import { parse } from "yaml";

// Mirrors runvault_engine::policy::EgressPolicy + scope::origin_matches.

export interface Scope {
  name: string;
  origins: string[];
  inject_header: string;
  vault_key: string;
  value_prefix?: string;
  value_suffix?: string;
}

export interface EgressPolicyFile {
  scopes: Scope[];
  passthrough_default: string;
  deny_hosts: string[];
  reject_agent_credentials: boolean;
}

export type Verdict = "passthrough" | "inject" | "deny";

export interface EgressRequest {
  method: string;
  scheme: string;
  host: string;
  port: number;
  origin: string;
  path: string;
}

export function originOf(scheme: string, host: string, port: number): string {
  const def = scheme === "https" ? 443 : scheme === "http" ? 80 : 0;
  return port !== 0 && port !== def
    ? `${scheme}://${host}:${port}`
    : `${scheme}://${host}`;
}

/** Exact mirror of scope::origin_matches (policy.rs). */
export function originMatches(pattern: string, origin: string): boolean {
  if (pattern === origin) return true;
  if (pattern.startsWith("*.")) {
    const patSuffix = pattern.slice(2);
    const oRest = origin.split("://")[1];
    if (oRest) {
      const hostport = oRest.split("/")[0] ?? oRest;
      const host = hostport.split(":")[0] ?? hostport;
      if (host === patSuffix || host.endsWith(`.${patSuffix}`)) return true;
    }
    return false;
  }
  return false;
}

/** Mirror of policy.rs host_matches for deny_hosts. */
export function hostMatches(pattern: string, host: string): boolean {
  if (pattern.startsWith("*.")) {
    const suffix = pattern.slice(2);
    return host === suffix || host.endsWith(`.${suffix}`);
  }
  return host === pattern;
}

export function evaluatePolicy(
  policy: EgressPolicyFile,
  req: EgressRequest,
  agentHasAuth: boolean
): Verdict {
  if (policy.reject_agent_credentials && agentHasAuth) return "deny";
  if (policy.deny_hosts.some((h) => hostMatches(h, req.host))) return "deny";
  for (const s of policy.scopes) {
    if (s.origins.some((o) => originMatches(o, req.origin))) return "inject";
  }
  return policy.passthrough_default === "deny" ? "deny" : "passthrough";
}

export function matchingScope(
  policy: EgressPolicyFile,
  req: EgressRequest
): Scope | undefined {
  return policy.scopes.find((s) =>
    s.origins.some((o) => originMatches(o, req.origin))
  );
}

/** Resolve the policy file the same way the CLI does: explicit path/env,
 * then ./policy.yaml, then ~/.runvault/policy.yaml. */
export function candidatePolicyPaths(): string[] {
  const paths: string[] = [];
  if (process.env.RUNVAULT_POLICY) paths.push(process.env.RUNVAULT_POLICY);
  paths.push(join(process.cwd(), "policy.yaml"));
  paths.push(join(homedir(), ".runvault", "policy.yaml"));
  return paths;
}

export async function loadPolicy(): Promise<{
  policy: EgressPolicyFile | null;
  path: string | null;
}> {
  for (const p of candidatePolicyPaths()) {
    if (!existsSync(p)) continue;
    try {
      const raw = parse(await readFile(p, "utf8")) as Record<string, unknown>;
      const scopes = Array.isArray(raw.scopes) ? (raw.scopes as Scope[]) : [];
      return {
        policy: {
          scopes,
          passthrough_default:
            typeof raw.passthrough_default === "string"
              ? raw.passthrough_default
              : "allow",
          deny_hosts: Array.isArray(raw.deny_hosts)
            ? (raw.deny_hosts as string[])
            : [],
          reject_agent_credentials:
            typeof raw.reject_agent_credentials === "boolean"
              ? raw.reject_agent_credentials
              : true,
        },
        path: p,
      };
    } catch {
      return { policy: null, path: p };
    }
  }
  return { policy: null, path: null };
}
