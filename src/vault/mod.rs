// The vault module: the encrypted file where credentials are stored (CP2: skeleton + encryption,
// CP3: entry list).
//
// Saving : vault JSON -> encrypted with the key from Argon2id -> header + data
//          -> written atomically (storage.rs).
// Opening: read header -> derive the key from the master password -> decrypt + check
//          authenticity -> JSON.
//
// Rust concepts that appear here: `enum` for errors, `?` for passing errors along,
// `Zeroizing<...>` for overwriting secrets with zeros when the variable is dropped,
// and serde (`Serialize`/`Deserialize`) for converting structs from/to JSON.

mod crypto;
mod entry;
mod format;
mod storage;
#[cfg(test)]
pub(crate) mod test_support;
mod throttle;

pub use crypto::calibrate;
pub use entry::{Changes, Entry};
pub use format::{KdfParams, VERSION as FORMAT_VERSION};
pub use throttle::check_delay;

use crate::clock;
use format::{Header, HEADER_LEN, NONCE_LEN, SALT_LEN};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

/// Minimum length of a new master password (used by the CLI and the web UI).
pub const MIN_MASTER_PASSWORD_CHARS: usize = 12;

#[derive(Debug)]
pub enum VaultError {
    Io(String),
    NotFound(PathBuf),
    AlreadyExists(PathBuf),
    InvalidFormat(&'static str),
    UnsupportedVersion(u16),
    /// A wrong password and a corrupt/modified file cannot be told apart cryptographically.
    WrongPasswordOrCorrupt,
    Crypto(String),
    EntryNotFound(String),
    EntryExists(String),
    InvalidEntry(&'static str),
    /// Too many consecutive wrong master passwords; the value is the remaining delay in seconds.
    TooManyAttempts(u64),
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) | Self::Crypto(message) => write!(f, "{message}"),
            Self::NotFound(path) => write!(
                f,
                "vault not found: {} (create one with `cm init`)",
                path.display()
            ),
            Self::AlreadyExists(path) => {
                write!(f, "file already exists: {} (not overwritten)", path.display())
            }
            Self::InvalidFormat(reason) => write!(f, "invalid vault file: {reason}"),
            Self::UnsupportedVersion(v) => write!(
                f,
                "vault format version {v} is not supported (this program understands version {FORMAT_VERSION})"
            ),
            Self::WrongPasswordOrCorrupt => {
                write!(f, "wrong master password, or the vault file is corrupt/modified")
            }
            Self::EntryNotFound(name) => write!(f, "entry not found: {name}"),
            Self::EntryExists(name) => write!(f, "entry already exists: {name}"),
            Self::InvalidEntry(reason) => write!(f, "invalid entry: {reason}"),
            Self::TooManyAttempts(seconds) => write!(
                f,
                "too many wrong master passwords; try again in {seconds} seconds"
            ),
        }
    }
}

impl VaultError {
    /// Wraps an I/O error with a description of the failed action, for use in `map_err`.
    fn from_io(action: &'static str) -> impl Fn(std::io::Error) -> Self {
        move |e| Self::Io(format!("could not {action}: {e}"))
    }
}

impl From<VaultError> for String {
    fn from(e: VaultError) -> String {
        e.to_string()
    }
}

/// The encrypted vault contents. `#[serde(default)]` lets a CP2 vault (only `created_at`) still
/// open with an empty entry list, so the file format did not need a new version.
#[derive(Serialize, Deserialize)]
pub struct VaultData {
    pub created_at: u64,
    #[serde(default)]
    pub entries: Vec<Entry>,
}

/// A vault that was opened successfully: the Argon2id parameters from the header and the
/// decrypted contents.
pub struct Vault {
    pub params: KdfParams,
    pub data: VaultData,
}

/// Creates a new vault file. Never overwrites an existing vault.
/// `cm init` already checks first (so it does not ask for a password in vain); the check here is
/// the last safeguard.
pub fn create(path: &Path, password: &str, params: KdfParams) -> Result<(), VaultError> {
    if path.exists() {
        return Err(VaultError::AlreadyExists(path.to_path_buf()));
    }
    let data = VaultData {
        created_at: clock::now_unix(),
        entries: Vec::new(),
    };
    storage::write_atomic(path, &seal(&data, password, params)?)
}

/// Opens a vault. A wrong password and a corrupt/modified file give the same error.
pub fn open(path: &Path, password: &str) -> Result<Vault, VaultError> {
    let bytes = std::fs::read(path).map_err(|e| match e.kind() {
        ErrorKind::NotFound => VaultError::NotFound(path.to_path_buf()),
        _ => VaultError::from_io("read the vault")(e),
    })?;
    unseal(&bytes, password)
}

/// Like `open`, but with a delay after repeated wrong master passwords (see throttle.rs).
/// A successful open clears the failure count; only a wrong password/corrupt file adds to it.
pub fn open_throttled(path: &Path, password: &str) -> Result<Vault, VaultError> {
    throttle::check_delay(path)?;
    let result = open(path, password);
    match &result {
        Ok(_) => throttle::reset(path),
        Err(VaultError::WrongPasswordOrCorrupt) => throttle::record_failure(path),
        Err(_) => {}
    }
    result
}

/// Saves the changed vault contents, with the same master password and parameters.
pub fn save(path: &Path, password: &str, vault: &Vault) -> Result<(), VaultError> {
    storage::write_atomic(path, &seal(&vault.data, password, vault.params)?)
}

/// Saves the vault with a new master password. `.bak` is rewritten because `write_atomic`
/// copies the old version there, and that old version can still be opened with the old password.
pub fn change_password(path: &Path, new_password: &str, vault: &Vault) -> Result<(), VaultError> {
    save(path, new_password, vault)?;
    storage::refresh_backup(path)
}

/// Writes an encrypted copy of the vault to `path` with its own export password. The format is
/// the same as a vault file (version, header, Argon2id, XChaCha20-Poly1305), so it can be opened
/// with `open` and there is no new cryptography or format. Never overwrites an existing file.
pub fn export(path: &Path, export_password: &str, vault: &Vault) -> Result<(), VaultError> {
    if path.exists() {
        return Err(VaultError::AlreadyExists(path.to_path_buf()));
    }
    storage::write_atomic(path, &seal(&vault.data, export_password, vault.params)?)
}

/// A fresh salt and nonce are made every time the vault is saved.
fn seal(data: &VaultData, password: &str, params: KdfParams) -> Result<Vec<u8>, VaultError> {
    params.validate()?;
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce);
    let header = Header {
        params,
        salt,
        nonce,
    }
    .to_bytes();

    let key = crypto::derive_key(password, &salt, &params)?;
    let json =
        Zeroizing::new(serde_json::to_vec(data).map_err(|e| VaultError::Crypto(e.to_string()))?);
    // The header is used as AAD: it is authenticated even though it is not encrypted.
    let ciphertext = crypto::encrypt(&key, &nonce, &header, &json)?;

    let mut file = header.to_vec();
    file.extend_from_slice(&ciphertext);
    Ok(file)
}

fn unseal(bytes: &[u8], password: &str) -> Result<Vault, VaultError> {
    let header = Header::parse(bytes)?;
    let (aad, ciphertext) = bytes.split_at(HEADER_LEN);
    let key = crypto::derive_key(password, &header.salt, &header.params)?;
    let json = crypto::decrypt(&key, &header.nonce, aad, ciphertext)?;
    let data = serde_json::from_slice(&json)
        .map_err(|_| VaultError::InvalidFormat("vault contents cannot be read"))?;
    Ok(Vault {
        params: header.params,
        data,
    })
}

#[cfg(test)]
mod tests;
