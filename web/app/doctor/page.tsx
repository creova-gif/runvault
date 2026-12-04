import { AppShell } from "@/components/AppShell";
import { existsSync } from "fs";
import { homedir } from "os";
import { join } from "path";
import { readTape } from "@/lib/tape";
import { loadPolicy } from "@/lib/policy";
import { connect } from "net";

export const dynamic = "force-dynamic";

interface Check {
  name: string;
  pass: boolean;
  hint: string;
  detail?: string;
}

function tcpReachable(host: string, port: number, timeoutMs = 500): Promise<boolean> {
  return new Promise((resolve) => {
    const sock = connect({ host, port });
    const done = (ok: boolean) => {
      sock.destroy();
      resolve(ok);
    };
    sock.setTimeout(timeoutMs);
    sock.once("connect", () => done(true));
    sock.once("timeout", () => done(false));
    sock.once("error", () => done(false));
  });
}

export default async function DoctorPage() {
  const home = homedir();
  const checks: Check[] = [];

  const caPath = join(home, ".runvault", "ca", "ca.pem");
  const caExists = existsSync(caPath);
  checks.push({
    name: "tenant CA generated",
    pass: caExists,
    hint: "run `runvault init`",
    detail: caPath,
  });

  const vaultExists = existsSync(join(home, ".runvault", "vault"));
  checks.push({
    name: "credential vault exists",
    pass: vaultExists,
    hint: "run `runvault vault init`",
    detail: join(home, ".runvault", "vault"),
  });

  const { entries, tapePath, missing } = await readTape();
  checks.push({
    name: "receipt tape",
    pass: !missing,
    hint: "start the broker with `runvault proxy`",
    detail: missing ? "no tape file" : `${entries.length} receipts`,
  });

  const { policy, path: policyPath } = await loadPolicy();
  checks.push({
    name: "policy file",
    pass: policy !== null,
    hint: "create policy.yaml — see policy.example.yaml",
    detail: policyPath ?? "not found",
  });

  // Proxy reachability — same canary as `runvault doctor` (TCP connect to the
  // listen addr; default 127.0.0.1:8787, overridable via RUNVAULT_PROXY).
  const proxyAddr = process.env.RUNVAULT_PROXY ?? "127.0.0.1:8787";
  const [ph, pp] = proxyAddr.split(":");
  const reachable = await tcpReachable(ph, Number(pp) || 8787);
  checks.push({
    name: "proxy reachable",
    pass: reachable,
    hint: "is `runvault proxy` running?",
    detail: proxyAddr,
  });

  const allOk = checks.every((c) => c.pass);

  return (
    <AppShell title="Doctor" meta={allOk ? "all checks passed" : "some checks failed"}>
      <div
        style={{
          background: "var(--color-surface)",
          border: "1px solid var(--color-border)",
          borderRadius: "var(--radius-lg)",
          overflow: "hidden",
          maxWidth: 720,
        }}
      >
        {checks.map((c) => (
          <div
            key={c.name}
            style={{
              display: "flex",
              alignItems: "baseline",
              gap: "var(--spacing-3)",
              padding: "var(--spacing-3) var(--spacing-4)",
              borderBottom: "1px solid var(--color-border)",
              fontSize: "var(--text-sm)",
            }}
          >
            <span
              aria-hidden
              style={{
                color: c.pass ? "var(--color-success)" : "var(--color-danger)",
                fontWeight: 700,
                width: 48,
                flexShrink: 0,
              }}
            >
              {c.pass ? "PASS" : "FAIL"}
            </span>
            <span style={{ color: "var(--color-text)", fontWeight: 600, width: 200, flexShrink: 0 }}>
              {c.name}
            </span>
            <span className="mono" style={{ color: "var(--color-text-faint)", fontSize: "var(--text-xs)", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
              {c.detail}
            </span>
            {!c.pass ? (
              <span style={{ marginLeft: "auto", color: "var(--color-warning)", fontSize: "var(--text-xs)" }}>
                {c.hint}
              </span>
            ) : null}
          </div>
        ))}
        <div
          style={{
            padding: "var(--spacing-3) var(--spacing-4)",
            fontSize: "var(--text-sm)",
            fontWeight: 600,
            color: allOk ? "var(--color-success)" : "var(--color-danger)",
          }}
        >
          doctor: {allOk ? "all checks passed" : "some checks failed"}
        </div>
      </div>
      <div style={{ marginTop: "var(--spacing-4)", fontSize: "var(--text-xs)", color: "var(--color-text-faint)" }}>
        Console doctor checks local state (CA, vault, tape, policy, proxy
        reachability). Agent-side env checks (HTTPS_PROXY, SSL_CERT_FILE) live in{" "}
        <code>runvault doctor</code>.
      </div>
    </AppShell>
  );
}
