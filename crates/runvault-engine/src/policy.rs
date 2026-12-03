//! Egress policy evaluation (D3/D4, ADR-001).
//!
//! Two traffic classes:
//! - **Passthrough** — no credential injection. Allowed or denied by
//!   `passthrough_default` and optional host denylist.
//! - **Credentialed** — a `vault://` scope whose origin allowlist matches.
//!   Injection happens only on exact host+scheme match; the agent never sees
//!   the secret.
//!
//! Default posture is deny for credentialed scopes; passthrough defaults to
//! allow (the broker's job is credential safety, not a firewall — users who
//! want egress lockdown add deny rules).

use crate::scope::{Scope, ScopePolicy};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    /// Forward without touching credentials.
    Passthrough,
    /// Inject `scope`'s credential into the request.
    Inject,
    /// Refuse the request.
    Deny,
}

#[derive(Debug)]
pub struct EgressRequest {
    pub method: String,
    pub scheme: String,
    pub host: String,
    pub port: u16,
    /// `scheme://host[:port]` canonical origin.
    pub origin: String,
    pub path: String,
}

impl EgressRequest {
    pub fn origin_of(scheme: &str, host: &str, port: u16) -> String {
        let default_port = match scheme {
            "https" => 443,
            "http" => 80,
            _ => 0,
        };
        if port != 0 && port != default_port {
            format!("{scheme}://{host}:{port}")
        } else {
            format!("{scheme}://{host}")
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct EgressPolicy {
    #[serde(default)]
    pub scopes: Vec<Scope>,
    /// `allow` | `deny` for requests matching no credential scope.
    #[serde(default = "default_passthrough")]
    pub passthrough_default: String,
    /// Hosts that are never reachable even via passthrough.
    #[serde(default)]
    pub deny_hosts: Vec<String>,
    /// When true, requests carrying any `Authorization`/`Proxy-Authorization`
    /// header from the agent are denied (prevents agents smuggling their own
    /// creds through the broker and bypassing scope accounting).
    #[serde(default = "default_true")]
    pub reject_agent_credentials: bool,
}

fn default_passthrough() -> String {
    "allow".to_string()
}
fn default_true() -> bool {
    true
}

impl EgressPolicy {
    pub fn load_yaml(path: &std::path::Path) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Ok(serde_yaml::from_str(&text)?)
    }

    /// Evaluate a request. `agent_has_auth` reports whether the agent sent its
    /// own Authorization header.
    pub fn evaluate(&self, req: &EgressRequest, agent_has_auth: bool) -> Verdict {
        if self.reject_agent_credentials && agent_has_auth {
            return Verdict::Deny;
        }
        if self.deny_hosts.iter().any(|h| host_matches(h, &req.host)) {
            return Verdict::Deny;
        }
        for scope in &self.scopes {
            if scope.allows_origin(&req.origin) {
                return Verdict::Inject;
            }
        }
        match self.passthrough_default.as_str() {
            "deny" => Verdict::Deny,
            _ => Verdict::Passthrough,
        }
    }

    /// Find the scope that would inject for this request, if any.
    pub fn matching_scope<'a>(&'a self, req: &EgressRequest) -> Option<&'a Scope> {
        self.scopes.iter().find(|s| s.allows_origin(&req.origin))
    }
}

fn host_matches(pattern: &str, host: &str) -> bool {
    if let Some(suffix) = pattern.strip_prefix("*.") {
        host == suffix || host.ends_with(&format!(".{suffix}"))
    } else {
        host == pattern
    }
}

/// Bridge from `scope::ScopePolicy` (YAML `scopes:` map) to `EgressPolicy`.
pub fn from_scope_policy(sp: &ScopePolicy, passthrough_default: &str) -> EgressPolicy {
    EgressPolicy {
        scopes: sp.scopes.values().cloned().collect(),
        passthrough_default: if passthrough_default.is_empty() {
            sp.default_action.clone()
        } else {
            passthrough_default.to_string()
        },
        deny_hosts: Vec::new(),
        reject_agent_credentials: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(origin: &str) -> EgressRequest {
        EgressRequest {
            method: "GET".into(),
            scheme: origin.split("://").next().unwrap_or("https").into(),
            host: origin
                .split("://")
                .nth(1)
                .unwrap_or("")
                .split(':')
                .next()
                .unwrap_or("")
                .into(),
            port: 443,
            origin: origin.into(),
            path: "/".into(),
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
            deny_hosts: vec![],
            reject_agent_credentials: true,
        }
    }

    #[test]
    fn inject_on_matching_origin() {
        assert_eq!(
            policy().evaluate(&req("https://api.github.com"), false),
            Verdict::Inject
        );
    }

    #[test]
    fn passthrough_on_unmatched_origin() {
        assert_eq!(
            policy().evaluate(&req("https://example.com"), false),
            Verdict::Passthrough
        );
    }

    #[test]
    fn agent_supplied_credentials_denied() {
        assert_eq!(
            policy().evaluate(&req("https://api.github.com"), true),
            Verdict::Deny
        );
    }

    #[test]
    fn deny_hosts_block_passthrough() {
        let mut p = policy();
        p.deny_hosts = vec!["evil.example.com".into()];
        assert_eq!(
            p.evaluate(&req("https://evil.example.com"), false),
            Verdict::Deny
        );
    }

    #[test]
    fn default_deny_blocks_everything_unmatched() {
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
}
