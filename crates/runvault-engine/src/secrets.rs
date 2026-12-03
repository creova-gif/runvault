//! Secret scrubbing — adapted from keelway-mcp-gateway `secrets.rs`.
//!
//! In-memory Aho-Corasick scrubber for broker-managed secrets across raw,
//! JSON-escaped, URL-encoded, and Base64 wire encodings, plus built-in
//! credential pattern scrubbing (AWS keys, GitHub tokens, PEM blocks).

use aho_corasick::AhoCorasick;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine as _;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use regex::Regex;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::LazyLock;

const MIN_SECRET_LEN: usize = 8;
pub const REDACTED_PLACEHOLDER: &str = "[REDACTED]";

static AWS_ACCESS_KEY_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?P<prefix>^|[^A-Za-z0-9_]|\\[nrt])AKIA[0-9A-Z]{16}\b").ok());
static GITHUB_TOKEN_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?P<prefix>^|[^A-Za-z0-9_]|\\[nrt])(?:gh[pousr]|github_pat)_[A-Za-z0-9_]{20,}\b")
        .ok()
});
static PEM_PRIVATE_KEY_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z0-9 ]*PRIVATE KEY-----")
        .ok()
});

/// In-memory scrubber for all credential material the broker holds.
#[derive(Debug, Clone)]
pub struct SecretScrubber {
    automaton: Option<AhoCorasick>,
    max_pattern_len: usize,
    pattern_scrubbing: bool,
}

impl SecretScrubber {
    pub fn new<I, S>(secrets: I) -> anyhow::Result<Self>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut patterns: BTreeSet<String> = BTreeSet::new();
        for s in secrets {
            let raw = s.as_ref();
            if raw.len() < MIN_SECRET_LEN {
                continue;
            }
            patterns.insert(raw.to_owned());
            if let Ok(json_quoted) = serde_json::to_string(raw) {
                let inner = json_quoted
                    .strip_prefix('"')
                    .and_then(|v| v.strip_suffix('"'))
                    .unwrap_or(&json_quoted);
                if inner.len() >= MIN_SECRET_LEN {
                    patterns.insert(inner.to_owned());
                }
            }
            let url_enc = utf8_percent_encode(raw, NON_ALPHANUMERIC).to_string();
            if url_enc.len() >= MIN_SECRET_LEN {
                patterns.insert(url_enc.clone());
                let dbl_enc = utf8_percent_encode(&url_enc, NON_ALPHANUMERIC).to_string();
                if dbl_enc.len() >= MIN_SECRET_LEN {
                    patterns.insert(dbl_enc);
                }
            }
            let b64 = BASE64_STANDARD.encode(raw.as_bytes());
            if b64.len() >= MIN_SECRET_LEN {
                patterns.insert(b64);
            }
            let hex_lo: String = raw.bytes().map(|b| format!("{b:02x}")).collect();
            if hex_lo.len() >= MIN_SECRET_LEN {
                patterns.insert(hex_lo.clone());
                patterns.insert(hex_lo.to_uppercase());
            }
        }

        if patterns.is_empty() {
            return Ok(Self {
                automaton: None,
                max_pattern_len: 0,
                pattern_scrubbing: true,
            });
        }

        let max_pattern_len = patterns.iter().map(String::len).max().unwrap_or(0);
        let pattern_vec: Vec<String> = patterns.into_iter().collect();
        let automaton =
            AhoCorasick::new(&pattern_vec).map_err(|e| anyhow::anyhow!("scrubber build: {e}"))?;

        Ok(Self {
            automaton: Some(automaton),
            max_pattern_len,
            pattern_scrubbing: true,
        })
    }

    pub fn empty() -> Self {
        Self {
            automaton: None,
            max_pattern_len: 0,
            pattern_scrubbing: true,
        }
    }

    pub fn with_pattern_scrubbing(mut self, enabled: bool) -> Self {
        self.pattern_scrubbing = enabled;
        self
    }

    pub fn max_pattern_len(&self) -> usize {
        self.max_pattern_len
    }

    /// Scrub all registered secret patterns and built-in credential patterns.
    pub fn scrub_str(&self, input: &str) -> String {
        let mut out = match &self.automaton {
            Some(ac) => {
                let mut buf = String::with_capacity(input.len());
                let mut last = 0usize;
                for m in ac.find_iter(input) {
                    buf.push_str(&input[last..m.start()]);
                    buf.push_str(REDACTED_PLACEHOLDER);
                    last = m.end();
                }
                buf.push_str(&input[last..]);
                buf
            }
            None => input.to_owned(),
        };

        if self.pattern_scrubbing {
            for re in [AWS_ACCESS_KEY_RE.as_ref(), GITHUB_TOKEN_RE.as_ref()]
                .into_iter()
                .flatten()
            {
                if let Cow::Owned(replaced) = re.replace_all(&out, "${prefix}[REDACTED]") {
                    out = replaced;
                }
            }
            if let Some(re) = PEM_PRIVATE_KEY_RE.as_ref() {
                if let Cow::Owned(replaced) = re.replace_all(&out, REDACTED_PLACEHOLDER) {
                    out = replaced;
                }
            }
        }

        out
    }

    /// Recursively scrub a JSON value; returns `(scrubbed, redacted_pointers)`.
    pub fn scrub_json(&self, value: &Value) -> (Value, Vec<String>) {
        let mut redacted = Vec::new();
        let scrubbed = self.scrub_json_inner(value, "", &mut redacted);
        (scrubbed, redacted)
    }

    fn scrub_json_inner(&self, value: &Value, pointer: &str, redacted: &mut Vec<String>) -> Value {
        match value {
            Value::String(s) => {
                let scrubbed = self.scrub_str(s);
                if scrubbed != *s {
                    redacted.push(pointer.to_owned());
                }
                Value::String(scrubbed)
            }
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .enumerate()
                    .map(|(i, item)| {
                        self.scrub_json_inner(item, &format!("{pointer}/{i}"), redacted)
                    })
                    .collect(),
            ),
            Value::Object(map) => {
                let mut out = serde_json::Map::with_capacity(map.len());
                for (k, v) in map {
                    let child = format!("{pointer}/{}", k.replace('~', "~0").replace('/', "~1"));
                    out.insert(k.clone(), self.scrub_json_inner(v, &child, redacted));
                }
                Value::Object(out)
            }
            other => other.clone(),
        }
    }

    /// Sliding-window streaming scrubber for chunked bodies.
    pub fn streaming(&self) -> StreamingScrubber<'_> {
        StreamingScrubber {
            scrubber: self,
            pending: String::new(),
        }
    }
}

/// Buffers up to `max_pattern_len - 1` bytes so secrets straddling chunk
/// boundaries cannot leak.
pub struct StreamingScrubber<'a> {
    scrubber: &'a SecretScrubber,
    pending: String,
}

impl<'a> StreamingScrubber<'a> {
    pub fn push_chunk(&mut self, chunk: &str) -> String {
        let keep_bytes = if self.scrubber.pattern_scrubbing {
            self.scrubber.max_pattern_len.saturating_sub(1).max(256)
        } else {
            self.scrubber.max_pattern_len.saturating_sub(1)
        };
        if keep_bytes == 0 {
            return self.scrubber.scrub_str(chunk);
        }
        self.pending.push_str(chunk);
        let scrubbed = self.scrubber.scrub_str(&self.pending);
        if scrubbed.len() <= keep_bytes {
            self.pending = scrubbed;
            return String::new();
        }
        let mut split_idx = scrubbed.len().saturating_sub(keep_bytes);
        while split_idx > 0 && !scrubbed.is_char_boundary(split_idx) {
            split_idx -= 1;
        }
        let emit = scrubbed[..split_idx].to_owned();
        self.pending = scrubbed[split_idx..].to_owned();
        emit
    }

    pub fn finish(&mut self) -> String {
        let tail = std::mem::take(&mut self.pending);
        self.scrubber.scrub_str(&tail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn scrubs_raw_json_url_and_base64_variants() -> anyhow::Result<()> {
        let secret = "ghp_super_secret_token_12345";
        let scrubber = SecretScrubber::new([secret])?;
        let b64 = BASE64_STANDARD.encode(secret.as_bytes());
        let url = utf8_percent_encode(secret, NON_ALPHANUMERIC).to_string();
        let out = scrubber.scrub_str(&format!("raw={secret} b64={b64} url={url}"));
        assert!(!out.contains(secret));
        assert!(!out.contains(&b64));
        assert!(!out.contains(&url));
        Ok(())
    }

    #[test]
    fn pattern_scrubbing_catches_aws_and_github() {
        let s = SecretScrubber::empty();
        let out = s.scrub_str("key AKIAIOSFODNN7EXAMPLE here");
        assert!(out.contains("[REDACTED]"));
        assert!(!out.contains("AKIAIOSFODNN7EXAMPLE"));
    }

    #[test]
    fn json_scrub_reports_pointers() -> anyhow::Result<()> {
        let s = SecretScrubber::new(["topsecretvalue"])?;
        let (v, ptrs) = s.scrub_json(&json!({"a": {"b": "topsecretvalue"}, "c": 1}));
        assert_eq!(ptrs, vec!["/a/b"]);
        assert_eq!(v["a"]["b"], "[REDACTED]");
        Ok(())
    }

    #[test]
    fn streaming_holds_back_partial_secret() -> anyhow::Result<()> {
        let secret = "ghp_abcdefghijklmnopqrstuvwx";
        let s = SecretScrubber::new([secret])?;
        let mut st = s.streaming();
        let first = st.push_chunk("prefix ghp_abcdef");
        assert!(!first.contains(secret));
        let rest = st.push_chunk("ghijklmnopqrstuvwx suffix");
        let tail = st.finish();
        let all = format!("{first}{rest}{tail}");
        assert!(!all.contains(secret));
        assert!(all.contains("[REDACTED]"));
        Ok(())
    }
}
