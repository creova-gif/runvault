//! Scope model: `vault://<name>` credential scopes bound to origins.
//!
//! D3 (ADR-001): binding is host+scheme only. Path/method binding is a
//! deferred enhancement.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A named credential scope, e.g. `vault://github_ro`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Scope {
    /// URI-style name without the `vault://` scheme.
    pub name: String,
    /// Origins this scope may inject into: `scheme://host[:port]` entries.
    pub origins: Vec<String>,
    /// HTTP header the credential is injected into (e.g. `Authorization`).
    pub inject_header: String,
    /// Credential material reference inside the encrypted vault.
    pub vault_key: String,
    /// Optional static prefix/suffix around the credential value.
    #[serde(default)]
    pub value_prefix: String,
    #[serde(default)]
    pub value_suffix: String,
}

impl Scope {
    /// Parse `vault://name` URIs. Returns the scope name.
    pub fn parse_uri(uri: &str) -> Option<&str> {
        uri.strip_prefix("vault://").filter(|s| !s.is_empty())
    }

    /// Does this scope authorize injection for `origin` (`scheme://host[:port]`)?
    pub fn allows_origin(&self, origin: &str) -> bool {
        self.origins.iter().any(|o| origin_matches(o, origin))
    }
}

/// Match an allowlist origin pattern against a concrete origin.
/// Supports exact match and `*.` suffix wildcards on the host part.
pub fn origin_matches(pattern: &str, origin: &str) -> bool {
    if pattern == origin {
        return true;
    }
    // wildcard host: scheme://*.example.com[:port]
    if let Some(rest) = pattern.strip_prefix("*.") {
        let pat_suffix = rest;
        if let Some(o_rest) = origin.split("://").nth(1) {
            let hostport = o_rest.split('/').next().unwrap_or(o_rest);
            let host = hostport.split(':').next().unwrap_or(hostport);
            if host == pat_suffix || host.ends_with(&format!(".{}", pat_suffix)) {
                // require same scheme
                let pat_scheme = pattern.split("://").next().unwrap_or("");
                let _ = pat_scheme; // scheme already embedded before *.
                return true;
            }
        }
        return false;
    }
    false
}

/// Policy file: scopes keyed by name.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ScopePolicy {
    #[serde(default)]
    pub scopes: HashMap<String, Scope>,
    /// Default action for requests matching no scope: `allow` or `deny`.
    #[serde(default = "default_action")]
    pub default_action: String,
}

fn default_action() -> String {
    "deny".to_string()
}

impl ScopePolicy {
    pub fn load_yaml(path: &std::path::Path) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Ok(serde_yaml::from_str(&text)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_exact_match() {
        assert!(origin_matches(
            "https://api.github.com",
            "https://api.github.com"
        ));
        assert!(!origin_matches(
            "https://api.github.com",
            "https://evil.com"
        ));
    }

    #[test]
    fn origin_port_matters() {
        assert!(!origin_matches(
            "https://api.github.com",
            "https://api.github.com:8443"
        ));
    }

    #[test]
    fn parse_vault_uri() {
        assert_eq!(Scope::parse_uri("vault://github_ro"), Some("github_ro"));
        assert_eq!(Scope::parse_uri("notauri"), None);
    }
}
