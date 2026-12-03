//! Live CONNECT/MITM integration test — the full HTTPS path:
//! client -> CONNECT -> tenant-CA leaf -> inner TLS -> policy ->
//! vault injection -> upstream TLS (private test CA) -> scrub -> response.
//!
//! The upstream origin uses a throwaway rcgen CA that the proxy trusts via
//! `ProxyState::with_upstream_roots` (the same mechanism enterprise
//! private-CA egress will use).

use http_body_util::Full;
use hyper::body::Bytes;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use rcgen::{CertificateParams, IsCa, KeyPair};
use runvault_engine::ca;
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
use tokio_rustls::TlsConnector;

const SECRET: &str = "rv_mitm_secret_fedcba9876543210";

fn free_port() -> u16 {
    // Bind-and-drop; small race is acceptable for tests.
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Minimal test CA -> leaf for `host`; returns (ca_cert_pem, leaf cert+key).
fn test_ca_and_leaf(host: &str) -> anyhow::Result<(Vec<u8>, Vec<u8>, Vec<u8>)> {
    let ca_key = KeyPair::generate()?;
    let mut ca_params = CertificateParams::new(Vec::<String>::new())?;
    ca_params.is_ca = IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    let ca_cert = ca_params.self_signed(&ca_key)?;
    let leaf_key = KeyPair::generate()?;
    let leaf =
        CertificateParams::new(vec![host.to_string()])?.signed_by(&leaf_key, &ca_cert, &ca_key)?;
    Ok((
        ca_cert.pem().into_bytes(),
        leaf.pem().into_bytes(),
        leaf_key.serialize_pem().into_bytes(),
    ))
}

/// TLS origin: one-shot server per connection, reports whether the injected
/// Authorization arrived and echoes the secret (to prove response scrubbing).
async fn spawn_tls_origin(cert_pem: Vec<u8>, key_pem: Vec<u8>, secret: &'static str) -> u16 {
    let port = free_port();
    let listener = TcpListener::bind(("127.0.0.1", port)).await.unwrap();
    let certs: Vec<rustls::pki_types::CertificateDer<'static>> =
        rustls_pemfile::certs(&mut &cert_pem[..])
            .collect::<Result<_, _>>()
            .unwrap();
    let key = rustls_pemfile::private_key(&mut &key_pem[..])
        .unwrap()
        .unwrap();
    let cfg = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .unwrap();
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(cfg));
    tokio::spawn(async move {
        loop {
            let (stream, _) = listener.accept().await.unwrap();
            let acceptor = acceptor.clone();
            tokio::spawn(async move {
                let tls = match acceptor.accept(stream).await {
                    Ok(t) => t,
                    Err(_) => return,
                };
                let io = TokioIo::new(tls);
                let svc = service_fn(move |req: Request<hyper::body::Incoming>| async move {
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

fn state_for_https(origin: &str, extra_root: Vec<u8>) -> anyhow::Result<Arc<ProxyState>> {
    let policy = EgressPolicy {
        scopes: vec![Scope {
            name: "tls_scope".into(),
            origins: vec![origin.to_string()],
            inject_header: "Authorization".into(),
            vault_key: "tls_key".into(),
            value_prefix: "Bearer ".into(),
            value_suffix: String::new(),
        }],
        passthrough_default: "deny".into(),
        deny_hosts: vec![],
        reject_agent_credentials: true,
    };
    let mut entries = BTreeMap::new();
    entries.insert("tls_key".to_string(), SECRET.to_string());
    let tape = Tape::open(
        std::env::temp_dir().join(format!("runvault-mitm-tape-{}.jsonl", std::process::id())),
    )?;
    Ok(Arc::new(ProxyState::with_upstream_roots(
        policy,
        Vault::from_entries(entries),
        tape,
        &[extra_root],
    )?))
}

fn spawn_proxy(state: Arc<ProxyState>, addr: SocketAddr) {
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("proxy runtime");
        rt.block_on(serve(addr, state)).expect("proxy serve");
    });
}

/// CONNECT through the proxy, then TLS-terminate with the tenant CA, then a
/// plain HTTP/1.1 request inside the tunnel. Returns the response text.
async fn mitm_request(
    proxy: SocketAddr,
    authority: &str,
    tenant_ca_pem: &[u8],
) -> anyhow::Result<String> {
    let mut s = TcpStream::connect(proxy).await?;
    s.write_all(format!("CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\n\r\n").as_bytes())
        .await?;
    // Read the CONNECT response head.
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        let n = s.read(&mut byte).await?;
        if n == 0 {
            anyhow::bail!("proxy closed during CONNECT");
        }
        head.push(byte[0]);
    }
    let head_str = String::from_utf8_lossy(&head);
    assert!(
        head_str.starts_with("HTTP/1.1 200"),
        "CONNECT refused: {head_str}"
    );

    // TLS over the tunnel, trusting the tenant CA for `127.0.0.1`.
    let _ = rustls::crypto::ring::default_provider().install_default();
    let ca_ders: Vec<rustls::pki_types::CertificateDer<'static>> =
        rustls_pemfile::certs(&mut &tenant_ca_pem[..]).collect::<Result<_, _>>()?;
    let mut roots = rustls::RootCertStore::empty();
    roots.add_parsable_certificates(ca_ders);
    let cfg = rustls::ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let connector = TlsConnector::from(Arc::new(cfg));
    let server_name = rustls::pki_types::ServerName::try_from("127.0.0.1")?;
    let mut tls = connector.connect(server_name, s).await?;

    tls.write_all(
        format!("GET / HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n\r\n").as_bytes(),
    )
    .await?;
    let mut out = Vec::new();
    tls.read_to_end(&mut out).await?;
    Ok(String::from_utf8_lossy(&out).to_string())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn https_mitm_injects_and_scrubs() -> anyhow::Result<()> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    // Leaf certs are per-host (no port), so spawn the origin first, then
    // build the policy scope for its actual port.
    let (upstream_ca_pem, leaf_cert, leaf_key) = test_ca_and_leaf("127.0.0.1")?;
    let origin_port = spawn_tls_origin(leaf_cert, leaf_key, SECRET).await;
    let authority = format!("127.0.0.1:{origin_port}");
    let origin = format!("https://{authority}");

    let state = state_for_https(&origin, upstream_ca_pem)?;
    let proxy_port = free_port();
    let proxy_addr: SocketAddr = format!("127.0.0.1:{proxy_port}").parse()?;
    spawn_proxy(state, proxy_addr);
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    // Client trusts the tenant CA (what `runvault init` prints for agents).
    let (tenant_ca_pem, _) = ca::ensure_ca()?;
    let text = mitm_request(proxy_addr, &authority, &tenant_ca_pem).await?;

    assert!(text.contains("auth_ok=true"), "injection failed: {text}");
    let body = text.split("\r\n\r\n").nth(1).unwrap_or("");
    assert!(!body.contains(SECRET), "secret leaked: {body}");
    assert!(body.contains("[REDACTED]"), "no redaction: {body}");
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn https_mitm_denies_unscoped_origin() -> anyhow::Result<()> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let (upstream_ca_pem, leaf_cert, leaf_key) = test_ca_and_leaf("127.0.0.1")?;
    let origin_port = spawn_tls_origin(leaf_cert, leaf_key, SECRET).await;
    let authority = format!("127.0.0.1:{origin_port}");
    // Scope allows a *different* port — this origin must be denied.
    let state = state_for_https("https://127.0.0.1:1", upstream_ca_pem)?;
    let proxy_port = free_port();
    let proxy_addr: SocketAddr = format!("127.0.0.1:{proxy_port}").parse()?;
    spawn_proxy(state, proxy_addr);
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    let (tenant_ca_pem, _) = ca::ensure_ca()?;
    let text = mitm_request(proxy_addr, &authority, &tenant_ca_pem).await?;
    assert!(
        text.contains("403") || text.contains("denied"),
        "expected deny, got: {text}"
    );
    Ok(())
}
