//! Tenant CA management: per-install root CA + per-host leaf certs for MITM.

use anyhow::{Context, Result};
use rcgen::{CertificateParams, KeyPair};
use std::path::PathBuf;

/// Directory holding the runvault CA material.
pub fn ca_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|h| h.join(".runvault").join("ca"))
        .unwrap_or_else(|| PathBuf::from(".runvault").join("ca"))
}

/// Generate (or load) the tenant root CA. Returns (cert_pem, key_pem).
pub fn ensure_ca() -> Result<(Vec<u8>, Vec<u8>)> {
    let dir = ca_dir();
    std::fs::create_dir_all(&dir).context("create ca dir")?;
    let cert_path = dir.join("ca.pem");
    let key_path = dir.join("ca-key.pem");
    if cert_path.exists() && key_path.exists() {
        let cert = std::fs::read(&cert_path)?;
        let key = std::fs::read(&key_path)?;
        return Ok((cert, key));
    }
    let key = KeyPair::generate()?;
    let mut params = CertificateParams::new(Vec::<String>::new())?;
    params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    let cert = params.self_signed(&key)?;
    std::fs::write(&cert_path, cert.pem())?;
    std::fs::write(&key_path, key.serialize_pem())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok((cert.pem().into_bytes(), key.serialize_pem().into_bytes()))
}

/// Issue a leaf certificate for `host` signed by the tenant CA.
/// Returns (cert_pem, key_pem).
pub fn issue_leaf(host: &str) -> Result<(Vec<u8>, Vec<u8>)> {
    let dir = ca_dir();
    let ca_cert_pem = std::fs::read_to_string(dir.join("ca.pem"))
        .context("tenant CA missing — run `runvault init`")?;
    let ca_key_pem = std::fs::read_to_string(dir.join("ca-key.pem"))?;
    let ca_key = KeyPair::from_pem(&ca_key_pem)?;
    let ca_params = rcgen::CertificateParams::from_ca_cert_pem(&ca_cert_pem)?;
    // Re-wrap params as a Certificate so `signed_by` can read issuer DN/AKI.
    let ca_cert = ca_params.self_signed(&ca_key)?;
    let leaf_key = KeyPair::generate()?;
    let mut leaf = CertificateParams::new(vec![host.to_string()])?;
    leaf.distinguished_name = rcgen::DistinguishedName::new();
    let cert = leaf.signed_by(&leaf_key, &ca_cert, &ca_key)?;
    Ok((
        cert.pem().into_bytes(),
        leaf_key.serialize_pem().into_bytes(),
    ))
}

/// Path helpers kept for tests/doctor.
pub fn ca_paths() -> (PathBuf, PathBuf) {
    let dir = ca_dir();
    (dir.join("ca.pem"), dir.join("ca-key.pem"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ca_files_exist_after_ensure() -> Result<()> {
        // ensure_ca writes to $HOME/.runvault — acceptable in dev; CI sets HOME
        // to a temp dir.
        let (cert, key) = ensure_ca()?;
        assert!(cert.starts_with(b"-----BEGIN CERTIFICATE-----"));
        assert!(key.starts_with(b"-----BEGIN"));
        Ok(())
    }
}
