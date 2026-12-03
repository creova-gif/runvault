//! Live-proxy integration test — exercises the real wire path:
//! plain-HTTP forward proxy -> policy -> vault injection -> upstream ->
//! decode -> scrub -> receipt tape.
//!
//! The CONNECT/MITM path is covered by the same `handle_request_inner`
//! pipeline after TLS termination; TLS-specific coverage (per-host leaf
//! certs, ALPN) is a follow-up requiring a trust-store fixture.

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
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const SECRET: &str = "rv_live_secret_0123456789abcdef";

async fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Origin server: reports the Authorization header it received and echoes
/// the secret back in the body (to prove the scrubber catches upstream echoes).
async fn spawn_origin(secret: &'static str) -> u16 {
    let port = free_port().await;
    let listener = TcpListener::bind(("127.0.0.1", port)).await.unwrap();
    tokio::spawn(async move {
        loop {
            let (stream, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                let io = TokioIo::new(stream);
                let svc = service_fn(move |req: Request<hyper::body::Incoming>| async move {
                    // Report whether the injected credential arrived intact —
                    // never echo the secret itself (the response body is scrubbed).
                    let auth_ok = req
                        .headers()
                        .get("authorization")
                        .and_then(|v| v.to_str().ok())
                        .map(|v| v == format!("Bearer {secret}"))
                        .unwrap_or(false);
                    let body = format!("auth_ok={auth_ok} echo={secret}");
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
            name: "test_scope".into(),
            origins: vec![origin.to_string()],
            inject_header: "Authorization".into(),
            vault_key: "test_key".into(),
            value_prefix: "Bearer ".into(),
            value_suffix: String::new(),
        }],
        passthrough_default: "deny".into(),
        deny_hosts: vec!["blocked.example".into()],
        reject_agent_credentials: true,
    };
    let mut entries = BTreeMap::new();
    entries.insert("test_key".to_string(), SECRET.to_string());
    let tape = Tape::open(
        std::env::temp_dir().join(format!("runvault-test-tape-{}.jsonl", std::process::id())),
    )?;
    Ok(Arc::new(ProxyState::new(
        policy,
        Vault::from_entries(entries),
        tape,
    )?))
}

/// Raw HTTP/1.1 request through the proxy; returns (status, body).
async fn proxy_request(proxy: SocketAddr, request: &str) -> (u16, String) {
    let mut s = TcpStream::connect(proxy).await.unwrap();
    s.write_all(request.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    // Read until close or a bounded amount; origin responses are small.
    let mut chunk = [0u8; 8192];
    loop {
        match tokio::time::timeout(std::time::Duration::from_secs(5), s.read(&mut chunk)).await {
            Ok(Ok(0)) | Err(_) => break,
            Ok(Ok(n)) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() > 200 {
                    // Give the body a moment then stop.
                    break;
                }
            }
            Ok(Err(_)) => break,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let status = text
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    (status, text)
}

/// `serve` is !Send (single-threaded LocalSet); run it on a dedicated OS
/// thread with its own current-thread runtime.
fn spawn_proxy(state: Arc<ProxyState>, addr: SocketAddr) {
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("proxy runtime");
        rt.block_on(serve(addr, state)).expect("proxy serve");
    });
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn injects_credential_and_scrubs_echo() -> anyhow::Result<()> {
    let origin_port = spawn_origin(SECRET).await;
    let origin = format!("http://127.0.0.1:{origin_port}");
    let state = state_for(&origin)?;
    let proxy_port = free_port().await;
    let proxy_addr: SocketAddr = format!("127.0.0.1:{proxy_port}").parse()?;
    spawn_proxy(state, proxy_addr);
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    let req = format!(
        "GET http://127.0.0.1:{origin_port}/data HTTP/1.1\r\nHost: 127.0.0.1:{origin_port}\r\nConnection: close\r\n\r\n"
    );
    let (status, text) = proxy_request(proxy_addr, &req).await;

    assert_eq!(status, 200, "response: {text}");
    // Origin must confirm it received the injected credential.
    assert!(
        text.contains("auth_ok=true"),
        "injection missing or wrong: {text}"
    );
    // ...but the client must never see the raw secret echoed back.
    let body = text.split("\r\n\r\n").nth(1).unwrap_or("");
    assert!(
        !body.contains(SECRET),
        "secret leaked in response body: {body}"
    );
    assert!(body.contains("[REDACTED]"), "no redaction in: {body}");
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn denies_unmatched_origin_and_agent_credentials() -> anyhow::Result<()> {
    let origin_port = spawn_origin(SECRET).await;
    let origin = format!("http://127.0.0.1:{origin_port}");
    let state = state_for(&origin)?;
    let proxy_port = free_port().await;
    let proxy_addr: SocketAddr = format!("127.0.0.1:{proxy_port}").parse()?;
    spawn_proxy(state, proxy_addr);
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    // 1. Unmatched origin (policy default is deny) -> 403.
    let (s1, _) = proxy_request(
        proxy_addr,
        "GET http://example.com/ HTTP/1.1\r\nHost: example.com\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert_eq!(s1, 403);

    // 2. Agent smuggling its own Authorization -> 403 even on allowed origin.
    let (s2, _) = proxy_request(
        proxy_addr,
        &format!(
            "GET http://127.0.0.1:{origin_port}/ HTTP/1.1\r\nHost: 127.0.0.1:{origin_port}\r\nAuthorization: Bearer agent-own-token\r\nConnection: close\r\n\r\n"
        ),
    )
    .await;
    assert_eq!(s2, 403);

    Ok(())
}
