//! E6a end-to-end benchmark: proxy overhead vs direct HTTP.
//!
//! Measures wall-clock latency for N sequential GETs to a local origin,
//! direct vs through `runvault proxy` (policy eval + injection + scrub on
//! every request). Run:
//!   cargo run -p runvault-engine --release --example proxy_bench

use http_body_util::Full;
use hyper::body::Bytes;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use runvault_engine::policy::EgressPolicy;
use runvault_engine::proxy::{serve, ProxyState};
use runvault_engine::receipts::Tape;
use runvault_engine::scope::Scope;
use runvault_engine::vault::Vault;
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const N: usize = 300;
const BODY: &str = "runvault benchmark payload ";

async fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

async fn spawn_origin() -> u16 {
    let port = free_port().await;
    let listener = TcpListener::bind(("127.0.0.1", port)).await.unwrap();
    tokio::spawn(async move {
        loop {
            let (stream, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                let io = TokioIo::new(stream);
                let svc = service_fn(|_req: Request<hyper::body::Incoming>| async move {
                    let body = BODY.repeat(40);
                    Ok::<_, std::convert::Infallible>(Response::new(Full::new(Bytes::from(body))))
                });
                let _ = hyper::server::conn::http1::Builder::new()
                    .serve_connection(io, svc)
                    .await;
            });
        }
    });
    port
}

fn state_for(origin: &str) -> anyhow::Result<Arc<ProxyState>> {
    let policy = EgressPolicy {
        scopes: vec![Scope {
            name: "bench".into(),
            origins: vec![origin.to_string()],
            inject_header: "Authorization".into(),
            vault_key: "bench_key".into(),
            value_prefix: "Bearer ".into(),
            value_suffix: String::new(),
        }],
        passthrough_default: "deny".into(),
        deny_hosts: vec![],
        reject_agent_credentials: true,
    };
    let mut entries = BTreeMap::new();
    entries.insert("bench_key".into(), "bench-secret-not-real".into());
    let tape = Tape::open(
        std::env::temp_dir().join(format!("runvault-bench-tape-{}.jsonl", std::process::id())),
    )?;
    Ok(Arc::new(ProxyState::new(
        policy,
        Vault::from_entries(entries),
        tape,
    )?))
}

/// One HTTP/1.1 request with Connection: close; returns (status, elapsed).
async fn roundtrip(target: &str, via_proxy: Option<SocketAddr>) -> std::time::Duration {
    let authority = target
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or("");
    let start = Instant::now();
    let mut s = if let Some(p) = via_proxy {
        TcpStream::connect(p).await.unwrap()
    } else {
        TcpStream::connect(authority).await.unwrap()
    };
    let req = if via_proxy.is_some() {
        // absolute-form through the proxy
        format!("GET {target} HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n\r\n")
    } else {
        format!("GET /bench HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n\r\n")
    };
    s.write_all(req.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match s.read(&mut chunk).await {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    start.elapsed()
}

fn pct(sorted: &[std::time::Duration], p: f64) -> f64 {
    let idx = ((sorted.len() - 1) as f64 * p / 100.0).round() as usize;
    sorted[idx].as_secs_f64() * 1000.0
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> anyhow::Result<()> {
    let origin_port = spawn_origin().await;
    let origin = format!("http://127.0.0.1:{origin_port}");
    let state = state_for(&origin)?;
    let proxy_port = free_port().await;
    let proxy_addr: SocketAddr = format!("127.0.0.1:{proxy_port}").parse()?;
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(serve(proxy_addr, state)).unwrap();
    });
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    // warmup
    for _ in 0..20 {
        let _ = roundtrip(&origin, None).await;
        let _ = roundtrip(&origin, Some(proxy_addr)).await;
    }

    let mut direct = Vec::with_capacity(N);
    let mut proxied = Vec::with_capacity(N);
    for _ in 0..N {
        direct.push(roundtrip(&format!("{origin}/bench"), None).await);
        proxied.push(roundtrip(&format!("{origin}/bench"), Some(proxy_addr)).await);
    }
    direct.sort();
    proxied.sort();

    println!("E6a proxy overhead — {N} sequential GETs, ~1KB body");
    println!(
        "direct : p50 {:.2}ms  p95 {:.2}ms  mean {:.2}ms",
        pct(&direct, 50.0),
        pct(&direct, 95.0),
        direct.iter().map(|d| d.as_secs_f64()).sum::<f64>() * 1000.0 / N as f64
    );
    println!(
        "proxied: p50 {:.2}ms  p95 {:.2}ms  mean {:.2}ms",
        pct(&proxied, 50.0),
        pct(&proxied, 95.0),
        proxied.iter().map(|d| d.as_secs_f64()).sum::<f64>() * 1000.0 / N as f64
    );
    let overhead = pct(&proxied, 50.0) - pct(&direct, 50.0);
    println!("median overhead: {overhead:.2}ms per request");
    Ok(())
}
