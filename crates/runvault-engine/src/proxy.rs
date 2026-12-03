//! Egress interceptor — forward proxy (plain HTTP) + CONNECT MITM (HTTPS).
//!
//! Pipeline per request:
//!   parse -> policy.evaluate -> [deny: 403 + receipt] -> [inject: add
//!   scope credential header] -> upstream -> decode Content-Encoding ->
//!   scrub injected-secret patterns -> re-emit -> receipt.
//!
//! Agents never receive raw credential material; the scrubber also catches
//! upstream echoes of injected secrets in responses (D5).
//!
//! Concurrency model: each accepted connection runs inside a
//! `tokio::task::LocalSet`. CONNECT tunnels are driven with
//! `spawn_local`, so no future in the proxy pipeline is required to be
//! `Send` — this keeps the MITM path free of `'static + Send` bounds that
//! hyper's upgrade API would otherwise impose.

use crate::ca;
use crate::policy::{EgressPolicy, EgressRequest, Verdict};
use crate::receipts::{Action, EgressReceipt, Tape};
use crate::scope::Scope;
use crate::secrets::SecretScrubber;
use crate::vault::Vault;
use anyhow::{Context, Result};
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Incoming;
use hyper::header::{
    HeaderMap, HeaderName, HeaderValue, AUTHORIZATION, CONTENT_ENCODING, CONTENT_LENGTH,
    PROXY_AUTHORIZATION,
};
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode, Uri};
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::TlsAcceptor;
use tracing::{debug, info, warn};

/// Max request/response body we buffer for decode+scrub. Larger bodies fail
/// closed (documented limitation; streaming scrub is a phase-1.5 item).
const MAX_SCRUB_BODY: usize = 8 * 1024 * 1024;

type Boxed = http_body_util::combinators::BoxBody<Bytes, hyper::Error>;
type HsResult = Result<Response<Boxed>, Infallible>;

pub struct ProxyState {
    pub policy: EgressPolicy,
    pub vault: Vault,
    pub tape: Mutex<Tape>,
    pub scrubber: SecretScrubber,
    pub client: Client<
        hyper_rustls::HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>,
        Full<Bytes>,
    >,
}

impl ProxyState {
    pub fn new(policy: EgressPolicy, vault: Vault, tape: Tape) -> Result<Self> {
        Self::with_upstream_roots(policy, vault, tape, &[])
    }

    /// Like [`ProxyState::new`] but trusts additional PEM-encoded root CAs for
    /// upstream connections — needed for private-CA egress origins and tests.
    pub fn with_upstream_roots(
        policy: EgressPolicy,
        vault: Vault,
        tape: Tape,
        extra_root_pems: &[Vec<u8>],
    ) -> Result<Self> {
        // rustls sees both aws-lc-rs and ring providers in the dep tree
        // (hyper-rustls pulls ring); pin ring before any TLS config is built.
        let _ = rustls::crypto::ring::default_provider().install_default();
        let secrets: Vec<String> = vault.secrets().cloned().collect();
        let scrubber = SecretScrubber::new(&secrets)?;
        let mut roots =
            rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        for pem in extra_root_pems {
            let ders = rustls_pemfile::certs(&mut &pem[..])
                .collect::<std::result::Result<Vec<_>, _>>()
                .context("parse extra root PEM")?;
            roots.add_parsable_certificates(ders);
        }
        let tls = rustls::ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth();
        let https = hyper_rustls::HttpsConnectorBuilder::new()
            .with_tls_config(tls)
            .https_or_http()
            .enable_http1()
            .build();
        let client = Client::builder(TokioExecutor::new()).build(https);
        Ok(Self {
            policy,
            vault,
            tape: Mutex::new(tape),
            scrubber,
            client,
        })
    }
}

/// Run the proxy until shutdown. `listen` e.g. `127.0.0.1:8787`.
///
/// The whole proxy runs on a single `LocalSet`: connection handlers and
/// CONNECT tunnels use `spawn_local`, so nothing in the pipeline needs
/// `Send`. Phase-1 targets a local dev/broker process; multi-threading the
/// hot path is a phase-2 concern.
pub async fn serve(listen: SocketAddr, state: Arc<ProxyState>) -> Result<()> {
    // rustls sees both aws-lc-rs and ring providers in the dep tree
    // (hyper-rustls pulls ring); pin ring for the MITM server config.
    let _ = rustls::crypto::ring::default_provider().install_default();
    // Ensure the tenant CA exists before accepting tunnels.
    let _ = ca::ensure_ca()?;
    let listener = TcpListener::bind(listen).await?;
    info!(%listen, "runvault proxy listening");
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async move {
            loop {
                let (stream, peer) = listener.accept().await?;
                let state = state.clone();
                tokio::task::spawn_local(async move {
                    if let Err(e) = handle_conn(stream, peer, state).await {
                        debug!(%peer, error = %e, "connection ended");
                    }
                });
            }
        })
        .await
}

async fn handle_conn(stream: TcpStream, peer: SocketAddr, state: Arc<ProxyState>) -> Result<()> {
    let io = hyper_util::rt::TokioIo::new(stream);
    let svc = service_fn(move |req: Request<Incoming>| {
        let state = state.clone();
        handle_request(req, state, None)
    });
    hyper::server::conn::http1::Builder::new()
        .serve_connection(io, svc)
        .with_upgrades()
        .await?;
    let _ = peer;
    Ok(())
}

fn empty() -> Boxed {
    Full::new(Bytes::new())
        .map_err(|never| match never {})
        .boxed()
}

fn respond(status: StatusCode) -> Response<Boxed> {
    Response::builder()
        .status(status)
        .body(empty())
        .unwrap_or_else(|_| Response::new(empty()))
}

/// Build the canonical EgressRequest from a proxy request.
/// `connect_authority` is `Some(host:port)` for requests inside a CONNECT tunnel
/// (scheme is then https regardless of the request URI form).
fn describe(req: &Request<Incoming>, connect_authority: Option<&str>) -> Option<EgressRequest> {
    let method = req.method().to_string();
    if req.method() == Method::CONNECT {
        let authority = connect_authority?;
        let (host, port) = split_authority(authority)?;
        let origin = EgressRequest::origin_of("https", host, port);
        return Some(EgressRequest {
            method,
            scheme: "https".into(),
            host: host.into(),
            port,
            origin,
            path: String::new(),
        });
    }
    let uri: &Uri = req.uri();
    if let Some(authority) = connect_authority {
        // Inside MITM tunnel: origin is the CONNECT authority, path is origin-form.
        let (host, port) = split_authority(authority)?;
        let path = uri
            .path_and_query()
            .map(|p| p.as_str())
            .unwrap_or("/")
            .to_string();
        let origin = EgressRequest::origin_of("https", host, port);
        return Some(EgressRequest {
            method,
            scheme: "https".into(),
            host: host.into(),
            port,
            origin,
            path,
        });
    }
    let (scheme, host, port, path) = if uri.scheme().is_some() {
        // absolute-form (forward proxy)
        (
            uri.scheme_str()?.to_string(),
            uri.host()?.to_string(),
            uri.port_u16()
                .unwrap_or(if uri.scheme_str() == Some("https") {
                    443
                } else {
                    80
                }),
            uri.path_and_query()
                .map(|p| p.as_str())
                .unwrap_or("/")
                .to_string(),
        )
    } else {
        // origin-form: recover host from Host header
        let host_hdr = req.headers().get(hyper::header::HOST)?.to_str().ok()?;
        let (h, p) = split_host_port(host_hdr);
        let scheme = "http".to_string();
        (
            scheme.clone(),
            h.to_string(),
            p,
            uri.path_and_query()
                .map(|x| x.as_str())
                .unwrap_or("/")
                .to_string(),
        )
    };
    let origin = EgressRequest::origin_of(&scheme, &host, port);
    Some(EgressRequest {
        method,
        scheme,
        host,
        port,
        origin,
        path,
    })
}

fn split_authority(a: &str) -> Option<(&str, u16)> {
    if let Some((h, p)) = a.rsplit_once(':') {
        Some((h, p.parse().ok()?))
    } else {
        Some((a, 443))
    }
}

fn split_host_port(h: &str) -> (&str, u16) {
    if let Some((host, port)) = h.rsplit_once(':') {
        if let Ok(p) = port.parse() {
            return (host, p);
        }
    }
    (h, 80)
}

fn agent_has_credentials(headers: &HeaderMap) -> bool {
    headers.contains_key(AUTHORIZATION) || headers.contains_key(PROXY_AUTHORIZATION)
}

/// Request handler shared by the plain-HTTP path and the MITM inner path.
/// `connect_authority` is `Some(host:port)` when serving inside a CONNECT tunnel.
async fn handle_request(
    req: Request<Incoming>,
    state: Arc<ProxyState>,
    connect_authority: Option<String>,
) -> HsResult {
    Ok(handle_request_inner(req, state, connect_authority).await)
}

async fn handle_request_inner(
    req: Request<Incoming>,
    state: Arc<ProxyState>,
    connect_authority: Option<String>,
) -> Response<Boxed> {
    // CONNECT: establish tunnel, MITM the inner TLS session.
    if req.method() == Method::CONNECT {
        let authority = connect_authority
            .clone()
            .or_else(|| req.uri().authority().map(|a| a.to_string()));
        let Some(authority) = authority else {
            return respond(StatusCode::BAD_REQUEST);
        };
        // spawn_local: runs on the proxy's LocalSet; no Send bound needed.
        tokio::task::spawn_local({
            let state = state.clone();
            async move {
                match hyper::upgrade::on(req).await {
                    Ok(upgraded) => {
                        if let Err(e) = mitm_tunnel(upgraded, &authority, state).await {
                            debug!(error = %e, "mitm tunnel failed");
                        }
                    }
                    Err(e) => warn!(error = %e, "CONNECT upgrade failed"),
                }
            }
        });
        return respond(StatusCode::OK);
    }

    let Some(desc) = describe(&req, connect_authority.as_deref()) else {
        return respond(StatusCode::BAD_REQUEST);
    };

    // Policy gate.
    let has_auth = agent_has_credentials(req.headers());
    let verdict = state.policy.evaluate(&desc, has_auth);
    if verdict == Verdict::Deny {
        record(
            &state,
            &desc,
            Action::Deny,
            403,
            0,
            0,
            0,
            Some("policy deny".into()),
        );
        let mut r = respond(StatusCode::FORBIDDEN);
        r.headers_mut().insert(
            hyper::header::CONTENT_TYPE,
            HeaderValue::from_static("text/plain"),
        );
        return Response::builder()
            .status(StatusCode::FORBIDDEN)
            .header("content-type", "text/plain")
            .body(
                Full::new(Bytes::from("runvault: request denied by policy\n"))
                    .map_err(|n| match n {})
                    .boxed(),
            )
            .unwrap_or(r);
    }

    // Credential injection.
    let scope: Option<Scope> = if verdict == Verdict::Inject {
        state.policy.matching_scope(&desc).cloned()
    } else {
        None
    };

    // Assemble upstream request headers (strip hop-by-hop + proxy auth).
    let upstream_uri = format!("{}{}", desc.origin, desc.path);
    let hop = [
        "connection",
        "keep-alive",
        "proxy-authenticate",
        "proxy-authorization",
        "te",
        "trailer",
        "transfer-encoding",
        "upgrade",
        "host",
    ];
    let mut headers = HeaderMap::new();
    for (k, v) in req.headers() {
        let kn = k.as_str().to_ascii_lowercase();
        if hop.contains(&kn.as_str()) {
            continue;
        }
        headers.insert(k.clone(), v.clone());
    }

    if let Some(scope) = &scope {
        if let Some(secret) = state.vault.get(&scope.vault_key) {
            let value = format!("{}{}{}", scope.value_prefix, secret, scope.value_suffix);
            if let (Ok(name), Ok(hv)) = (
                HeaderName::from_bytes(scope.inject_header.as_bytes()),
                HeaderValue::from_str(&value),
            ) {
                headers.insert(name, hv);
            }
        }
    }

    let method = req.method().clone();
    let body_bytes = match Limited::new(req.into_body(), MAX_SCRUB_BODY)
        .collect()
        .await
    {
        Ok(c) => c.to_bytes(),
        Err(_) => {
            record(
                &state,
                &desc,
                Action::Deny,
                413,
                0,
                0,
                0,
                Some("request body too large".into()),
            );
            return respond(StatusCode::PAYLOAD_TOO_LARGE);
        }
    };

    let mut upstream_req = match Request::builder()
        .method(method)
        .uri(&upstream_uri)
        .body(Full::new(body_bytes.clone()))
    {
        Ok(r) => r,
        Err(_) => return respond(StatusCode::INTERNAL_SERVER_ERROR),
    };
    *upstream_req.headers_mut() = headers;

    let resp = match state.client.request(upstream_req).await {
        Ok(r) => r,
        Err(e) => {
            warn!(origin = %desc.origin, error = %e, "upstream request failed");
            record(
                &state,
                &desc,
                Action::Deny,
                502,
                body_bytes.len() as u64,
                0,
                0,
                Some("upstream error".into()),
            );
            return respond(StatusCode::BAD_GATEWAY);
        }
    };

    let status = resp.status().as_u16();
    let resp_status = resp.status();
    let resp_headers = resp.headers().clone();
    let resp_body = match Limited::new(resp.into_body(), MAX_SCRUB_BODY)
        .collect()
        .await
    {
        Ok(c) => c.to_bytes(),
        Err(_) => {
            // Oversized body: fail closed rather than emit an unscubbed body.
            record(
                &state,
                &desc,
                Action::Deny,
                502,
                body_bytes.len() as u64,
                0,
                0,
                Some("response too large to scrub".into()),
            );
            return respond(StatusCode::BAD_GATEWAY);
        }
    };

    // D5: decode Content-Encoding before scanning, then re-emit identity.
    let (decoded, was_encoded) = match decode_body(&resp_headers, &resp_body) {
        Ok(v) => v,
        Err(e) => {
            warn!(error = %e, "response decode failed");
            record(
                &state,
                &desc,
                Action::Deny,
                502,
                body_bytes.len() as u64,
                0,
                0,
                Some("undecodable response".into()),
            );
            return respond(StatusCode::BAD_GATEWAY);
        }
    };
    let scrubbed = state.scrubber.scrub_str(&decoded);
    let redactions = u32::from(scrubbed != decoded);
    let out_body = scrubbed.into_bytes();

    let mut out_headers = HeaderMap::new();
    for (k, v) in &resp_headers {
        let kn = k.as_str().to_ascii_lowercase();
        if hop.contains(&kn.as_str()) || kn == "content-length" || kn == "content-encoding" {
            continue;
        }
        out_headers.insert(k.clone(), v.clone());
    }
    out_headers.insert(
        CONTENT_LENGTH,
        HeaderValue::from_str(&out_body.len().to_string()).unwrap_or(HeaderValue::from_static("0")),
    );
    let _ = was_encoded; // content-encoding always stripped; body re-emitted decoded
    let _ = CONTENT_ENCODING;

    record(
        &state,
        &desc,
        action_of(scope.is_some()),
        status,
        body_bytes.len() as u64,
        out_body.len() as u64,
        redactions,
        None,
    );

    let mut out = Response::builder().status(resp_status);
    for (k, v) in &out_headers {
        out = out.header(k, v);
    }
    out.body(
        Full::new(Bytes::from(out_body))
            .map_err(|n| match n {})
            .boxed(),
    )
    .unwrap_or_else(|_| respond(StatusCode::INTERNAL_SERVER_ERROR))
}

fn action_of(injected: bool) -> Action {
    if injected {
        Action::Inject
    } else {
        Action::Allow
    }
}

/// Decode gzip/deflate/br response bodies to identity (D5).
/// Returns (text, was_encoded). Unknown encodings are an error (fail closed).
fn decode_body(headers: &HeaderMap, body: &Bytes) -> Result<(String, bool)> {
    let enc = headers
        .get(CONTENT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    if enc.is_empty() || enc == "identity" {
        return Ok((String::from_utf8_lossy(body).into_owned(), false));
    }
    use std::io::Read;
    let decoded: Vec<u8> = match enc.as_str() {
        "gzip" | "x-gzip" => {
            let mut d = flate2::read::GzDecoder::new(&body[..]);
            let mut out = Vec::new();
            d.read_to_end(&mut out)?;
            out
        }
        "deflate" => {
            let mut d = flate2::read::ZlibDecoder::new(&body[..]);
            let mut out = Vec::new();
            d.read_to_end(&mut out)?;
            out
        }
        "br" => {
            let mut d = brotli::Decompressor::new(&body[..], 4096);
            let mut out = Vec::new();
            d.read_to_end(&mut out)?;
            out
        }
        other => anyhow::bail!("unsupported content-encoding: {other}"),
    };
    Ok((String::from_utf8_lossy(&decoded).into_owned(), true))
}

/// After CONNECT 200, terminate TLS with a per-host leaf cert and serve the
/// inner HTTP session through the same policy pipeline.
async fn mitm_tunnel(
    upgraded: hyper::upgrade::Upgraded,
    authority: &str,
    state: Arc<ProxyState>,
) -> Result<()> {
    let (host, _port) = split_authority(authority).context("bad CONNECT authority")?;
    let (cert_pem, key_pem) = ca::issue_leaf(host)?;
    let key = rustls_pemfile::private_key(&mut &key_pem[..])
        .context("parse leaf key")?
        .context("no leaf key")?;
    let certs: Vec<rustls::pki_types::CertificateDer<'static>> =
        rustls_pemfile::certs(&mut &cert_pem[..]).collect::<Result<_, _>>()?;
    let mut cfg = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)?;
    cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
    let acceptor = TlsAcceptor::from(Arc::new(cfg));

    let io = hyper_util::rt::TokioIo::new(upgraded);
    let tls = acceptor.accept(io).await.context("TLS accept")?;
    let tls_io = hyper_util::rt::TokioIo::new(tls);
    let authority = authority.to_string();
    let svc = service_fn(move |req: Request<Incoming>| {
        let state = state.clone();
        let auth = authority.clone();
        handle_request(req, state, Some(auth))
    });
    hyper::server::conn::http1::Builder::new()
        .serve_connection(tls_io, svc)
        .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn record(
    state: &ProxyState,
    desc: &EgressRequest,
    action: Action,
    status: u16,
    bytes_out: u64,
    bytes_in: u64,
    redactions: u32,
    deny_reason: Option<String>,
) {
    let scope = state.policy.matching_scope(desc).map(|s| s.name.clone());
    let receipt = EgressReceipt {
        seq: 0,
        ts: String::new(),
        action,
        method: desc.method.clone(),
        origin: desc.origin.clone(),
        path: desc.path.clone(),
        scope,
        status,
        bytes_out,
        bytes_in,
        redactions,
        deny_reason,
        prev_hash: String::new(),
        entry_hash: String::new(),
    };
    if let Ok(mut tape) = state.tape.lock() {
        if let Err(e) = tape.append(receipt) {
            warn!(error = %e, "tape append failed");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_gzip_roundtrip() {
        use std::io::Write;
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        enc.write_all(b"hello secret").unwrap();
        let compressed = enc.finish().unwrap();
        let mut h = HeaderMap::new();
        h.insert(CONTENT_ENCODING, HeaderValue::from_static("gzip"));
        let (text, was) = decode_body(&h, &Bytes::from(compressed)).unwrap();
        assert!(was);
        assert_eq!(text, "hello secret");
    }

    #[test]
    fn decode_identity_passthrough() {
        let h = HeaderMap::new();
        let (text, was) = decode_body(&h, &Bytes::from_static(b"plain")).unwrap();
        assert!(!was);
        assert_eq!(text, "plain");
    }

    #[test]
    fn decode_unknown_encoding_fails_closed() {
        let mut h = HeaderMap::new();
        h.insert(CONTENT_ENCODING, HeaderValue::from_static("zstd"));
        assert!(decode_body(&h, &Bytes::from_static(b"x")).is_err());
    }
}
