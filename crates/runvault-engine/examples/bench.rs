//! E6a benchmark harness — measures the two hot paths every RunVault moat
//! claim depends on: secret scrubbing throughput and policy-eval latency.
//!
//! Run: `cargo run -p runvault-engine --release --example bench`
//!
//! These are microbenchmarks of components, not end-to-end proxy latency.
//! Network-path benchmarks (CONNECT handshake, MITM overhead vs direct TLS)
//! are tracked in docs/evaluation/ and require the live-proxy harness.

use runvault_engine::policy::{EgressPolicy, EgressRequest, Verdict};
use runvault_engine::scope::Scope;
use runvault_engine::secrets::SecretScrubber;
use std::hint::black_box;
use std::time::Instant;

const ITERS: usize = 100_000;

fn bench_scrub() {
    let secrets: Vec<String> = (0..64)
        .map(|i| format!("rv_bench_secret_{i:04}_{}", "x".repeat(40)))
        .collect();
    let scrubber = SecretScrubber::new(&secrets).expect("scrubber");
    let body = format!("{}", "lorem ipsum dolor sit amet ".repeat(200));

    // warmup
    for _ in 0..1_000 {
        black_box(scrubber.scrub_str(black_box(&body)));
    }
    let start = Instant::now();
    let mut out_len = 0usize;
    for _ in 0..ITERS {
        out_len += scrubber.scrub_str(black_box(&body)).len();
    }
    let elapsed = start.elapsed();
    let mib = (body.len() * ITERS) as f64 / (1024.0 * 1024.0);
    println!(
        "scrub_str: {:.1} MiB/s ({:.2} ms total, {} bytes out)",
        mib / elapsed.as_secs_f64(),
        elapsed.as_secs_f64() * 1000.0,
        out_len
    );
}

fn bench_policy() {
    let policy = EgressPolicy {
        scopes: (0..32)
            .map(|i| Scope {
                name: format!("s{i}"),
                origins: vec![format!("https://api{i}.example.com")],
                inject_header: "Authorization".into(),
                vault_key: format!("k{i}"),
                value_prefix: String::new(),
                value_suffix: String::new(),
            })
            .collect(),
        passthrough_default: "allow".into(),
        deny_hosts: vec![],
        reject_agent_credentials: true,
    };
    let req = EgressRequest {
        method: "GET".into(),
        scheme: "https".into(),
        host: "unmatched.example.net".into(),
        port: 443,
        origin: "https://unmatched.example.net".into(),
        path: "/".into(),
    };
    let mut hits = 0usize;
    let start = Instant::now();
    for _ in 0..ITERS {
        if policy.evaluate(black_box(&req), false) == Verdict::Passthrough {
            hits += 1;
        }
    }
    let elapsed = start.elapsed();
    println!(
        "policy.evaluate (32 scopes, miss): {:.0} evals/sec ({hits} passthrough)",
        ITERS as f64 / elapsed.as_secs_f64()
    );
}

fn main() {
    println!("RunVault E6a microbenchmarks ({} iters)", ITERS);
    bench_scrub();
    bench_policy();
    println!("NOTE: end-to-end proxy latency benchmarks pending live harness.");
}
