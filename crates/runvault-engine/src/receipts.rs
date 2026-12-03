//! Egress receipts (E1) — hash-chained, secret-redacted audit records.
//!
//! Every brokered or denied request produces a receipt. Receipts form a
//! SHA-256 hash chain so `runvault receipt verify` can prove the tape has not
//! been tampered with. Signing (ed25519) is a phase-1.5 addition; the chain
//! already detects modification.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// One brokered/denied egress event. Never contains raw credentials or bodies.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EgressReceipt {
    pub seq: u64,
    pub ts: String, // RFC3339
    pub action: Action,
    pub method: String,
    pub origin: String,
    pub path: String,
    pub scope: Option<String>,
    pub status: u16,
    pub bytes_out: u64,
    pub bytes_in: u64,
    pub redactions: u32,
    pub deny_reason: Option<String>,
    pub prev_hash: String,
    pub entry_hash: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Allow,
    Deny,
    Inject,
}

impl EgressReceipt {
    /// Compute the canonical hash input (everything except entry_hash).
    fn hash_input(&self) -> String {
        let mut h = Sha256::new();
        h.update(self.seq.to_le_bytes());
        h.update(self.ts.as_bytes());
        h.update(serde_json::to_vec(&self.action).unwrap_or_default());
        h.update(self.method.as_bytes());
        h.update(self.origin.as_bytes());
        h.update(self.path.as_bytes());
        h.update(self.scope.as_deref().unwrap_or("").as_bytes());
        h.update(self.status.to_le_bytes());
        h.update(self.bytes_out.to_le_bytes());
        h.update(self.bytes_in.to_le_bytes());
        h.update(self.redactions.to_le_bytes());
        h.update(self.deny_reason.as_deref().unwrap_or("").as_bytes());
        h.update(self.prev_hash.as_bytes());
        hex::encode(h.finalize())
    }

    /// Finalize `entry_hash` from current fields.
    pub fn seal(&mut self) {
        self.entry_hash = self.hash_input();
    }

    /// Recompute and compare — tamper check for one entry.
    pub fn verify(&self) -> bool {
        self.entry_hash == self.hash_input()
    }
}

/// Append-only receipt tape at `~/.runvault/tape.jsonl` (or given path).
pub struct Tape {
    path: PathBuf,
    last_hash: String,
    seq: u64,
}

impl Tape {
    pub fn open(path: PathBuf) -> anyhow::Result<Self> {
        let mut last_hash = String::from("GENESIS");
        let mut seq = 0u64;
        if path.exists() {
            for line in
                std::io::BufRead::lines(std::io::BufReader::new(std::fs::File::open(&path)?))
            {
                let line = line?;
                if line.trim().is_empty() {
                    continue;
                }
                if let Ok(r) = serde_json::from_str::<EgressReceipt>(&line) {
                    last_hash = r.entry_hash.clone();
                    seq = r.seq;
                }
            }
        }
        Ok(Self {
            path,
            last_hash,
            seq,
        })
    }

    /// Append a receipt, chaining it to the previous entry. Returns the sealed
    /// receipt (also written to disk).
    pub fn append(&mut self, mut r: EgressReceipt) -> anyhow::Result<EgressReceipt> {
        self.seq += 1;
        r.seq = self.seq;
        r.prev_hash = self.last_hash.clone();
        if r.ts.is_empty() {
            r.ts = chrono::Utc::now().to_rfc3339();
        }
        r.seal();
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        use std::io::Write;
        writeln!(f, "{}", serde_json::to_string(&r)?)?;
        self.last_hash = r.entry_hash.clone();
        Ok(r)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Verify an entire tape file: chain linkage + per-entry hashes.
pub fn verify_tape(path: &Path) -> anyhow::Result<(u64, bool)> {
    let mut expected_prev = "GENESIS".to_string();
    let mut count = 0u64;
    let reader = std::io::BufReader::new(std::fs::File::open(path)?);
    for line in std::io::BufRead::lines(reader) {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let r: EgressReceipt = serde_json::from_str(&line)
            .map_err(|e| anyhow::anyhow!("corrupt receipt line {}: {e}", count + 1))?;
        if r.prev_hash != expected_prev {
            return Ok((count, false));
        }
        if !r.verify() {
            return Ok((count, false));
        }
        expected_prev = r.entry_hash.clone();
        count += 1;
    }
    Ok((count, true))
}

pub fn default_tape_path() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|h| h.join(".runvault").join("tape.jsonl"))
        .unwrap_or_else(|| PathBuf::from(".runvault").join("tape.jsonl"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_links_and_verifies() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("tape.jsonl");
        let mut tape = Tape::open(path.clone())?;
        for i in 0..3 {
            tape.append(EgressReceipt {
                seq: 0,
                ts: String::new(),
                action: Action::Allow,
                method: "GET".into(),
                origin: "https://api.example.com".into(),
                path: "/x".into(),
                scope: None,
                status: 200,
                bytes_out: i,
                bytes_in: i * 2,
                redactions: 0,
                deny_reason: None,
                prev_hash: String::new(),
                entry_hash: String::new(),
            })?;
        }
        let (n, ok) = verify_tape(&path)?;
        assert_eq!(n, 3);
        assert!(ok);
        Ok(())
    }

    #[test]
    fn tamper_is_detected() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("tape.jsonl");
        let mut tape = Tape::open(path.clone())?;
        tape.append(EgressReceipt {
            seq: 0,
            ts: String::new(),
            action: Action::Allow,
            method: "GET".into(),
            origin: "https://a".into(),
            path: "/".into(),
            scope: None,
            status: 200,
            bytes_out: 0,
            bytes_in: 0,
            redactions: 0,
            deny_reason: None,
            prev_hash: String::new(),
            entry_hash: String::new(),
        })?;
        tape.append(EgressReceipt {
            seq: 0,
            ts: String::new(),
            action: Action::Deny,
            method: "POST".into(),
            origin: "https://b".into(),
            path: "/".into(),
            scope: None,
            status: 403,
            bytes_out: 0,
            bytes_in: 0,
            redactions: 0,
            deny_reason: Some("policy".into()),
            prev_hash: String::new(),
            entry_hash: String::new(),
        })?;
        // Corrupt the first line's status.
        let text = std::fs::read_to_string(&path)?;
        let tampered = text.replacen("\"status\":200", "\"status\":201", 1);
        std::fs::write(&path, tampered)?;
        let (_, ok) = verify_tape(&path)?;
        assert!(!ok);
        Ok(())
    }
}
