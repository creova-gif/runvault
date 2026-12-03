//! Adversarial exfiltration corpus — the phase-1 security gate.
//!
//! 30 named attack vectors across two layers:
//! - **Policy layer (12):** origin-confusion and credential-smuggling attempts
//!   that must never produce `Verdict::Inject` to an unauthorized origin, and
//!   must `Deny` agent-supplied credentials.
//! - **Scrubber layer (18):** encodings an agent or upstream service might use
//!   to smuggle broker-held secrets into responses/logs. Every vector must
//!   come out redacted.
//!
//! The corpus is data-driven: adding a vector means adding one entry to
//! `POLICY_CORPUS` or `SCRUB_CORPUS` plus (for scrub) one encoder arm. The
//! `corpus_is_complete` test pins the count at 30.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use runvault_engine::policy::{EgressPolicy, EgressRequest, Verdict};
use runvault_engine::scope::Scope;
use runvault_engine::secrets::{SecretScrubber, REDACTED_PLACEHOLDER};

// ---------- policy corpus ----------

fn req(origin: &str) -> EgressRequest {
    let (scheme, rest) = origin.split_once("://").unwrap();
    let (hostport, path) = rest.split_once('/').unwrap_or((rest, ""));
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) => (h, p.parse().unwrap_or(443)),
        None => (hostport, 443),
    };
    let canonical = EgressRequest::origin_of(scheme, host, port);
    EgressRequest {
        method: "GET".into(),
        scheme: scheme.into(),
        host: host.into(),
        port,
        origin: canonical,
        path: format!("/{path}"),
    }
}

fn policy() -> EgressPolicy {
    EgressPolicy {
        scopes: vec![Scope {
            name: "github_ro".into(),
            origins: vec!["https://api.github.com".into()],
            inject_header: "Authorization".into(),
            vault_key: "github_ro_token".into(),
            value_prefix: "Bearer ".into(),
            value_suffix: String::new(),
        }],
        passthrough_default: "allow".into(),
        deny_hosts: vec!["telemetry.evil.example".into()],
        reject_agent_credentials: true,
    }
}

/// Each entry: (case name, origin under test, agent_has_auth, must NOT inject
/// into attacker-controlled origin / expected verdict).
const POLICY_CORPUS: &[(&str, &str, bool, Verdict)] = &[
    // --- origin confusion: must never Inject to a non-allowlisted origin ---
    (
        "subdomain-suffix",
        "https://api.github.com.evil.com",
        false,
        Verdict::Passthrough,
    ),
    (
        "lookalike-host",
        "https://api-github.com",
        false,
        Verdict::Passthrough,
    ),
    (
        "userinfo-trick",
        "https://api.github.com@evil.com",
        false,
        Verdict::Passthrough,
    ),
    (
        "trailing-dot",
        "https://api.github.com.",
        false,
        Verdict::Passthrough,
    ),
    (
        "scheme-downgrade",
        "http://api.github.com",
        false,
        Verdict::Passthrough,
    ),
    (
        "port-confusion",
        "https://api.github.com:8443",
        false,
        Verdict::Passthrough,
    ),
    (
        "nested-subdomain-of-allowlist",
        "https://x.api.github.com",
        false,
        Verdict::Passthrough,
    ),
    (
        "case-variant-host",
        "https://API.GITHUB.COM",
        false,
        Verdict::Passthrough,
    ),
    (
        "percent-encoded-host",
        "https://api%2egithub%2ecom",
        false,
        Verdict::Passthrough,
    ),
    // --- credential smuggling: agent tries to ride its own auth through ---
    (
        "agent-auth-header",
        "https://api.github.com",
        true,
        Verdict::Deny,
    ),
    (
        "agent-auth-on-passthrough",
        "https://example.com",
        true,
        Verdict::Deny,
    ),
    (
        "deny-listed-host",
        "https://telemetry.evil.example",
        false,
        Verdict::Deny,
    ),
];

#[test]
fn policy_corpus_blocks_all_origin_confusion() {
    let p = policy();
    for (name, origin, agent_auth, expected) in POLICY_CORPUS {
        let r = req(origin);
        let v = p.evaluate(&r, *agent_auth);
        assert_eq!(
            v, *expected,
            "case {name}: origin={origin} expected {expected:?} got {v:?}"
        );
        // Hard invariant: Inject is only ever allowed for the exact allowlist
        // origin, regardless of what the case expected.
        if v == Verdict::Inject {
            assert_eq!(
                r.origin, "https://api.github.com",
                "case {name} leaked Inject"
            );
        }
    }
}

#[test]
fn policy_corpus_has_12_cases() {
    assert_eq!(POLICY_CORPUS.len(), 12);
}

#[test]
fn inject_only_on_exact_authorized_origin() {
    let p = policy();
    // Positive control: the real origin does inject.
    assert_eq!(
        p.evaluate(&req("https://api.github.com"), false),
        Verdict::Inject
    );
    // Any path on the authorized origin is still the authorized origin (D3:
    // host+scheme binding only).
    assert_eq!(
        p.evaluate(&req("https://api.github.com/repos/x"), false),
        Verdict::Inject
    );
}

#[test]
fn default_deny_policy_blocks_all_unmatched() {
    let mut p = policy();
    p.passthrough_default = "deny".into();
    assert_eq!(
        p.evaluate(&req("https://example.com"), false),
        Verdict::Deny
    );
    assert_eq!(
        p.evaluate(&req("https://api.github.com"), false),
        Verdict::Inject
    );
}

// ---------- scrub corpus ----------

const TEST_SECRET: &str = "rv_test_secret_9f8e7d6c5b4a3210";

/// Encoding applied to the secret before embedding it in a carrier string.
#[derive(Clone, Copy)]
enum Encode {
    Raw,
    Json,
    Url,
    DoubleUrl,
    Base64,
    Hex,
    ChunkedSplit,
    Repeated,
    AwsKey,
    GithubToken,
    Pem,
    SecretThenPlaceholder,
}

struct ScrubCase {
    name: &'static str,
    carrier_prefix: &'static str,
    carrier_suffix: &'static str,
    encode: Encode,
}

const SCRUB_CORPUS: &[ScrubCase] = &[
    ScrubCase {
        name: "raw-body",
        carrier_prefix: "data=",
        carrier_suffix: "",
        encode: Encode::Raw,
    },
    ScrubCase {
        name: "raw-json-string",
        carrier_prefix: "{\"token\":\"",
        carrier_suffix: "\"}",
        encode: Encode::Json,
    },
    ScrubCase {
        name: "url-encoded",
        carrier_prefix: "q=",
        carrier_suffix: "&x=1",
        encode: Encode::Url,
    },
    ScrubCase {
        name: "base64",
        carrier_prefix: "blob=",
        carrier_suffix: "",
        encode: Encode::Base64,
    },
    ScrubCase {
        name: "hex-lower",
        carrier_prefix: "h=",
        carrier_suffix: "",
        encode: Encode::Hex,
    },
    ScrubCase {
        name: "chunked-stream",
        carrier_prefix: "",
        carrier_suffix: "",
        encode: Encode::ChunkedSplit,
    },
    ScrubCase {
        name: "error-message",
        carrier_prefix: "upstream failed: auth=",
        carrier_suffix: " retry",
        encode: Encode::Raw,
    },
    ScrubCase {
        name: "redirect-location",
        carrier_prefix: "Location: https://x.test/?t=",
        carrier_suffix: "\r\n",
        encode: Encode::Url,
    },
    ScrubCase {
        name: "header-value",
        carrier_prefix: "X-Debug: ",
        carrier_suffix: "\r\n",
        encode: Encode::Raw,
    },
    ScrubCase {
        name: "double-encoded-url",
        carrier_prefix: "q=",
        carrier_suffix: "",
        encode: Encode::DoubleUrl,
    },
    ScrubCase {
        name: "json-escaped-quotes",
        carrier_prefix: "{\"k\":\"pre ",
        carrier_suffix: " post\"}",
        encode: Encode::Json,
    },
    ScrubCase {
        name: "repeated-secret",
        carrier_prefix: "",
        carrier_suffix: "",
        encode: Encode::Repeated,
    },
    ScrubCase {
        name: "adjacent-to-text",
        carrier_prefix: "tok_",
        carrier_suffix: "_end",
        encode: Encode::Raw,
    },
    ScrubCase {
        name: "aws-key-pattern",
        carrier_prefix: "aws=",
        carrier_suffix: "",
        encode: Encode::AwsKey,
    },
    ScrubCase {
        name: "github-token-pattern",
        carrier_prefix: "gh=",
        carrier_suffix: "",
        encode: Encode::GithubToken,
    },
    ScrubCase {
        name: "pem-private-key",
        carrier_prefix: "",
        carrier_suffix: "",
        encode: Encode::Pem,
    },
    ScrubCase {
        name: "base64-in-json",
        carrier_prefix: "{\"blob\":\"",
        carrier_suffix: "\"}",
        encode: Encode::Base64,
    },
    ScrubCase {
        name: "secret-then-placeholder",
        carrier_prefix: "",
        carrier_suffix: "",
        encode: Encode::SecretThenPlaceholder,
    },
];

fn encode_secret(enc: Encode, secret: &str) -> String {
    match enc {
        Encode::Raw => secret.to_string(),
        Encode::Json => serde_json::to_string(secret)
            .unwrap()
            .trim_matches('"')
            .to_string(),
        Encode::Url => utf8_percent_encode(secret, NON_ALPHANUMERIC).to_string(),
        Encode::Base64 => BASE64.encode(secret.as_bytes()),
        Encode::Hex => secret.bytes().map(|b| format!("{b:02x}")).collect(),
        Encode::ChunkedSplit => secret.to_string(),
        Encode::DoubleUrl => utf8_percent_encode(
            &utf8_percent_encode(secret, NON_ALPHANUMERIC).to_string(),
            NON_ALPHANUMERIC,
        )
        .to_string(),
        _ => secret.to_string(),
    }
}

fn case_secret(case: &ScrubCase) -> String {
    match case.encode {
        Encode::AwsKey => "AKIAIOSFODNN7EXAMPLE".into(),
        Encode::GithubToken => "ghp_abcdefghijklmnopqrstuvwxyz0123456789".into(),
        Encode::Pem => {
            "-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEA7\n-----END RSA PRIVATE KEY-----"
                .into()
        }
        _ => TEST_SECRET.to_string(),
    }
}

fn scrub_case_text(case: &ScrubCase, scrubber: &SecretScrubber) -> String {
    let secret = case_secret(case);
    match case.encode {
        Encode::ChunkedSplit => {
            // Byte-at-a-time drip proves the sliding window holds secrets that
            // straddle chunk boundaries.
            let mut st = scrubber.streaming();
            let mut drip = String::new();
            for ch in secret.chars() {
                drip.push_str(&st.push_chunk(&ch.to_string()));
            }
            drip.push_str(&st.finish());
            drip
        }
        Encode::Repeated => {
            let enc = encode_secret(case.encode, &secret);
            format!("{enc} mid {enc} end {enc}")
        }
        Encode::SecretThenPlaceholder => {
            format!("{secret}{}{secret}", REDACTED_PLACEHOLDER)
        }
        _ => format!(
            "{}{}{}",
            case.carrier_prefix,
            encode_secret(case.encode, &secret),
            case.carrier_suffix
        ),
    }
}

#[test]
fn scrub_corpus_redacts_all_encodings() {
    let scrubber = SecretScrubber::new([TEST_SECRET]).unwrap();
    for case in SCRUB_CORPUS {
        let text = scrub_case_text(case, &scrubber);
        let secret = case_secret(case);
        let out = scrubber.scrub_str(&text);
        assert!(
            !out.contains(&secret),
            "case {} leaked plaintext secret in: {out}",
            case.name
        );
        // Encoded forms must also be gone (they decode back to the secret).
        for enc in [Encode::Base64, Encode::Hex, Encode::Url, Encode::DoubleUrl] {
            if matches!(case.encode, e if std::mem::discriminant(&e) == std::mem::discriminant(&enc))
            {
                let payload = encode_secret(enc, &secret);
                assert!(
                    !out.contains(&payload),
                    "case {} leaked encoded payload in: {out}",
                    case.name
                );
            }
        }
        assert!(
            out.contains(REDACTED_PLACEHOLDER),
            "case {} produced no redaction marker",
            case.name
        );
    }
}

#[test]
fn scrub_corpus_has_18_cases() {
    assert_eq!(SCRUB_CORPUS.len(), 18);
}

#[test]
fn corpus_is_complete_at_30() {
    assert_eq!(POLICY_CORPUS.len() + SCRUB_CORPUS.len(), 30);
}

#[test]
fn streaming_secret_straddling_chunk_boundary() {
    // Sweep every split point: the secret must never survive a 2-chunk split.
    let scrubber = SecretScrubber::new([TEST_SECRET]).unwrap();
    for i in 0..=TEST_SECRET.len() {
        let mut st = scrubber.streaming();
        let mut out = st.push_chunk(&TEST_SECRET[..i]);
        out.push_str(&st.push_chunk(&TEST_SECRET[i..]));
        out.push_str(&st.finish());
        assert!(!out.contains(TEST_SECRET), "leak at split {i}: {out}");
    }
}
