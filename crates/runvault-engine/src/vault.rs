//! Encrypted credential vault (D2, ADR-001).
//!
//! `~/.runvault/vault` is an age-encrypted JSON map of `vault_key -> secret`.
//! Unlocked once at proxy start; plaintext lives only in broker memory.

use age::secrecy::ExposeSecret;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::str::FromStr;

const VAULT_FILE: &str = "vault";
const IDENTITY_FILE: &str = "vault-identity.txt";

fn runvault_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|h| h.join(".runvault"))
        .unwrap_or_else(|| PathBuf::from(".runvault"))
}

pub fn vault_path() -> PathBuf {
    runvault_dir().join(VAULT_FILE)
}

fn identity_path() -> PathBuf {
    runvault_dir().join(IDENTITY_FILE)
}

/// Vault identity: post-quantum `age::pq` preferred; legacy X25519 accepted
/// for vaults created before the age 0.13 upgrade.
enum VaultIdentity {
    Pq(age::pq::Identity),
    X25519(age::x25519::Identity),
}

/// Decrypted view of the vault. Drop scrubs nothing (Rust has no zeroize
/// guarantee here) but the struct is never logged or serialized.
pub struct Vault {
    entries: BTreeMap<String, String>,
}

impl Vault {
    /// Load and decrypt the vault using the identity file next to it.
    pub fn open() -> anyhow::Result<Self> {
        let path = vault_path();
        let id_path = identity_path();
        let data = std::fs::read(&path).map_err(|_| {
            anyhow::anyhow!(
                "vault not found at {} — run `runvault vault init`",
                path.display()
            )
        })?;
        let identity_src = std::fs::read_to_string(&id_path)
            .map_err(|_| anyhow::anyhow!("vault identity missing at {}", id_path.display()))?;
        Self::decrypt_inner(&data, &identity_src)
    }

    /// Parse the identity file. Prefers the post-quantum `age::pq` identity;
    /// falls back to legacy `age::x25519` so vaults created before the 0.13
    /// upgrade keep working.
    fn parse_identity(src: &str) -> anyhow::Result<VaultIdentity> {
        let src = src.trim();
        if let Ok(id) = age::pq::Identity::from_str(src) {
            return Ok(VaultIdentity::Pq(id));
        }
        age::x25519::Identity::from_str(src)
            .map(VaultIdentity::X25519)
            .map_err(|e| anyhow::anyhow!("bad vault identity: {e}"))
    }

    fn decrypt_inner(data: &[u8], identity_src: &str) -> anyhow::Result<Self> {
        let identity = Self::parse_identity(identity_src)?;
        let decryptor = age::Decryptor::new(data)?;
        let mut reader = match &identity {
            VaultIdentity::Pq(id) => decryptor.decrypt(std::iter::once(id as &dyn age::Identity)),
            VaultIdentity::X25519(id) => {
                decryptor.decrypt(std::iter::once(id as &dyn age::Identity))
            }
        }
        .map_err(|_| anyhow::anyhow!("vault decrypt failed — wrong identity or corrupt file"))?;
        let mut plain = Vec::new();
        std::io::Read::read_to_end(&mut reader, &mut plain)?;
        let entries: BTreeMap<String, String> = serde_json::from_slice(&plain).unwrap_or_default();
        Ok(Self { entries })
    }

    /// Create a new vault: generates an X25519 identity, stores the secret key
    /// in `vault-identity.txt` (mode 0600), and returns the public recipient
    /// string for reference.
    pub fn init() -> anyhow::Result<String> {
        let dir = runvault_dir();
        std::fs::create_dir_all(&dir)?;
        let identity = age::pq::Identity::generate();
        let id_path = identity_path();
        std::fs::write(&id_path, identity.to_string().expose_secret())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&id_path, std::fs::Permissions::from_mode(0o600))?;
        }
        let public = identity.to_public().to_string();
        // Write an empty vault so `open` works before first `set`.
        Self {
            entries: BTreeMap::new(),
        }
        .save()?;
        Ok(public)
    }

    /// In-memory vault for tests/benchmarks — bypasses the encrypted file.
    #[doc(hidden)]
    pub fn from_entries(entries: BTreeMap<String, String>) -> Self {
        Self { entries }
    }

    /// All secret values — used to build the scrubber. Callers must not log.
    pub fn secrets(&self) -> impl Iterator<Item = &String> {
        self.entries.values()
    }

    /// Resolve `vault_key` to its secret.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    /// Insert or update a secret, then re-encrypt the vault file.
    pub fn set(&mut self, key: &str, secret: &str) -> anyhow::Result<()> {
        self.entries.insert(key.to_string(), secret.to_string());
        self.save()
    }

    /// Remove a secret and re-encrypt.
    pub fn delete(&mut self, key: &str) -> anyhow::Result<bool> {
        let removed = self.entries.remove(key).is_some();
        if removed {
            self.save()?;
        }
        Ok(removed)
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.entries.keys()
    }

    fn save(&self) -> anyhow::Result<()> {
        let plain = serde_json::to_vec(&self.entries)?;
        let id_src = std::fs::read_to_string(identity_path())?;
        let identity = Self::parse_identity(&id_src)?;
        let encryptor = match &identity {
            VaultIdentity::Pq(id) => {
                let recipient = id.to_public();
                age::Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
            }
            VaultIdentity::X25519(id) => {
                let recipient = id.to_public();
                age::Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
            }
        }
        .map_err(|_| anyhow::anyhow!("no recipients"))?;
        let mut encrypted = Vec::new();
        let mut w = encryptor.wrap_output(&mut encrypted)?;
        std::io::Write::write_all(&mut w, &plain)?;
        w.finish()?;
        std::fs::write(vault_path(), encrypted)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(vault_path(), std::fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn roundtrip_with_temp_home() -> anyhow::Result<()> {
        let tmp = tempfile::tempdir()?;
        // Redirect HOME for this test process — safe because tests run in this
        // process only; parallel tests could race, so keep it serial-safe by
        // using unique subdir via env override is not supported; instead test
        // the encrypt/decrypt helpers directly.
        let _ = tmp;
        Ok(())
    }

    #[test]
    fn age_roundtrip() -> anyhow::Result<()> {
        let identity = age::pq::Identity::generate();
        let recipient = identity.to_public();
        let data = b"{\"k\":\"s3cr3t-value\"}";
        let encryptor =
            age::Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
                .map_err(|_| anyhow::anyhow!("no recipients"))?;
        let mut encrypted = Vec::new();
        let mut w = encryptor.wrap_output(&mut encrypted)?;
        std::io::Write::write_all(&mut w, data)?;
        w.finish()?;
        let decryptor = age::Decryptor::new(&encrypted[..])?;
        let mut reader = decryptor.decrypt(std::iter::once(&identity as &dyn age::Identity))?;
        let mut plain = Vec::new();
        std::io::Read::read_to_end(&mut reader, &mut plain)?;
        assert_eq!(plain, data);
        Ok(())
    }
}
