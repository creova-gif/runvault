//! Contract fixture dumper — the Rust engine is the source of truth for
//! policy verdicts and receipt hashes. This example evaluates
//! `tests/contract/cases.json` and emits the expected results as JSON.
//! The web console's TypeScript ports (`web/lib/policy.ts`,
//! `web/lib/verify.ts`) are diffed against this output by vitest, so any
//! drift between the engine and the console fails CI.
//!
//! Usage:
//!   cargo run -p runvault-engine --example contract_dump
//!   cargo run -p runvault-engine --example contract_dump -- --check tests/contract/expected.json

use runvault_engine::policy::{EgressPolicy, EgressRequest, Verdict};
use runvault_engine::receipts::{Action, EgressReceipt};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Deserialize)]
struct Cases {
    policies: Vec<PolicyCase>,
    receipts: Vec<ReceiptCase>,
}

#[derive(Deserialize)]
struct PolicyCase {
    name: String,
    policy: EgressPolicy,
    requests: Vec<RequestCase>,
}

#[derive(Deserialize)]
struct RequestCase {
    name: String,
    method: String,
    scheme: String,
    host: String,
    port: u16,
    path: String,
    agent_has_auth: bool,
}

#[derive(Deserialize)]
struct ReceiptCase {
    seq: u64,
    ts: String,
    action: Action,
    method: String,
    origin: String,
    path: String,
    scope: Option<String>,
    status: u16,
    bytes_out: u64,
    bytes_in: u64,
    redactions: u32,
    deny_reason: Option<String>,
    prev_hash: String,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

fn verdict_str(v: Verdict) -> &'static str {
    match v {
        Verdict::Passthrough => "passthrough",
        Verdict::Inject => "inject",
        Verdict::Deny => "deny",
    }
}

fn main() -> anyhow::Result<()> {
    let cases_path = repo_root().join("tests/contract/cases.json");
    let cases: Cases = serde_json::from_str(&std::fs::read_to_string(&cases_path)?)?;

    let mut policy_results = Vec::new();
    for case in &cases.policies {
        let verdicts: Vec<Value> = case
            .requests
            .iter()
            .map(|r| {
                let req = EgressRequest {
                    method: r.method.clone(),
                    scheme: r.scheme.clone(),
                    host: r.host.clone(),
                    port: r.port,
                    origin: EgressRequest::origin_of(&r.scheme, &r.host, r.port),
                    path: r.path.clone(),
                };
                json!({
                    "name": r.name,
                    "origin": req.origin,
                    "verdict": verdict_str(case.policy.evaluate(&req, r.agent_has_auth)),
                    "scope": case.policy
                        .matching_scope(&req)
                        .map(|s| s.name.clone()),
                })
            })
            .collect();
        policy_results.push(json!({ "policy": case.name, "requests": verdicts }));
    }

    let receipt_hashes: Vec<Value> = cases
        .receipts
        .iter()
        .map(|r| {
            let mut receipt = EgressReceipt {
                seq: r.seq,
                ts: r.ts.clone(),
                action: r.action,
                method: r.method.clone(),
                origin: r.origin.clone(),
                path: r.path.clone(),
                scope: r.scope.clone(),
                status: r.status,
                bytes_out: r.bytes_out,
                bytes_in: r.bytes_in,
                redactions: r.redactions,
                deny_reason: r.deny_reason.clone(),
                prev_hash: r.prev_hash.clone(),
                entry_hash: String::new(),
            };
            receipt.seal();
            json!({ "seq": r.seq, "entry_hash": receipt.entry_hash })
        })
        .collect();

    let out = json!({
        "policies": policy_results,
        "receipts": receipt_hashes,
    });
    let rendered = serde_json::to_string_pretty(&out)?;

    if std::env::args().nth(1).is_some_and(|a| a == "--check") {
        let expected_path = std::env::args()
            .nth(2)
            .map(PathBuf::from)
            .unwrap_or_else(|| repo_root().join("tests/contract/expected.json"));
        let expected: Value = serde_json::from_str(&std::fs::read_to_string(&expected_path)?)?;
        if expected == out {
            println!("contract fixtures up to date: {}", expected_path.display());
        } else {
            eprintln!(
                "contract fixtures STALE: {} differs from current engine output.\n\
                 Regenerate with: cargo run -p runvault-engine --example contract_dump \
                 > tests/contract/expected.json",
                expected_path.display()
            );
            std::process::exit(1);
        }
        return Ok(());
    }

    println!("{rendered}");
    Ok(())
}
