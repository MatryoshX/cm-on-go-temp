// The vault module: the encrypted file where credentials are stored (CP2: skeleton + encryption,
// CP3: entry list, CP8: format version 2 with a wrapped data key).
//
// Keys: a random data key (DEK) encrypts the contents; the DEK is stored in the file header,
// wrapped with a key (KEK) that Argon2id derives from the master password.
//
// Saving : vault JSON -> encrypted with the DEK -> header + data -> written atomically
//          (storage.rs). No master password and no Argon2id run are needed.
// Opening: read header -> derive the KEK from the master password -> unwrap the DEK ->
//          decrypt + check authenticity -> JSON.
// Version 1 to 3 files still open; the first save writes version 4 (see `save`).
//
// Rust concepts that appear here: `enum` for errors, `?` for passing errors along,
// `Zeroizing<...>` for overwriting secrets with zeros when the variable is dropped,
// and serde (`Serialize`/`Deserialize`) for converting structs from/to JSON.

mod backup;
mod crypto;
mod entry;
mod format;
mod storage;
#[cfg(test)]
pub(crate) mod test_support;
mod throttle;

pub use backup::{backup, backup_to_file, open_backup, restore, BACKUP_MAGIC};
pub use crypto::calibrate;
pub use entry::{clean_secret_key, Changes, Entry};
pub use format::{KdfParams, VERSION as FORMAT_VERSION};
pub use throttle::check_delay;

use crate::clock;
use crypto::Key;
use format::{Header, Parsed, HEADER_LEN, NONCE_LEN, SALT_LEN, WRAPPED_KEY_LEN};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;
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
    /// The file given to `restore` does not start with the backup marker.
    NotABackup,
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
                "vault format version {v} is not supported (this program understands versions 1 to {FORMAT_VERSION})"
            ),
            Self::NotABackup => write!(
                f,
                "this file is not a backup made by cm (make one with `cm backup` or the Backup page)"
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

/// What an open vault needs to be saved again without the master password: the data key and
/// the header fields that wrap it.
struct Protection {
    dek: Key,
    salt: [u8; SALT_LEN],
    wrap_nonce: [u8; NONCE_LEN],
    wrapped_key: [u8; WRAPPED_KEY_LEN],
}

impl Protection {
    /// A new random data key, wrapped with `kek` (derived with `params` from `salt`).
    fn wrap_new_key(
        kek: &Key,
        params: &KdfParams,
        salt: [u8; SALT_LEN],
    ) -> Result<Self, VaultError> {
        let dek = crypto::random_key();
        let mut wrap_nonce = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut wrap_nonce);
        let aad = Header::wrap_aad(format::VERSION, params, &salt, &wrap_nonce);
        let wrapped_key = crypto::wrap_key(kek, &wrap_nonce, &aad, &dek)?;
        Ok(Self {
            dek,
            salt,
            wrap_nonce,
            wrapped_key,
        })
    }

    /// A new data key protected by `password`, with a fresh salt.
    fn from_password(password: &str, params: &KdfParams) -> Result<Self, VaultError> {
        params.validate()?;
        let mut salt = [0u8; SALT_LEN];
        OsRng.fill_bytes(&mut salt);
        let kek = crypto::derive_key(password, &salt, params)?;
        Self::wrap_new_key(&kek, params, salt)
    }
}

/// A vault that was opened successfully: the Argon2id parameters from the header and the
/// decrypted contents. It keeps the data key, so it can be saved without the master password.
pub struct Vault {
    pub params: KdfParams,
    pub data: VaultData,
    protection: Protection,
    file_version: u16,
}

impl Vault {
    /// The format version of the file this vault was opened from.
    pub fn file_version(&self) -> u16 {
        self.file_version
    }
}

/// The unlock time the Argon2id parameters are calibrated for.
pub const UNLOCK_TARGET: Duration = Duration::from_millis(1000);

/// Creates a new vault file. Never overwrites an existing vault.
/// `cm init` already checks first (so it does not ask for a password in vain); the check here is
/// the last safeguard.
pub fn create(path: &Path, password: &str, params: KdfParams) -> Result<(), VaultError> {
    let data = VaultData {
        created_at: clock::now_unix(),
        entries: Vec::new(),
    };
    write_new(path, &data, password, &params)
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

/// Saves the changed vault contents. The current version is always written; if the file being replaced is
/// an older vault, it is first kept as `<vault>.v<N>` (never overwritten) and that
/// path is returned, so the caller can tell the user.
pub fn save(path: &Path, vault: &Vault) -> Result<Option<PathBuf>, VaultError> {
    replace(path, &vault.data, &vault.params, &vault.protection)
}

/// Saves the vault with a new master password. A new data key is made too: otherwise someone
/// with an old copy of the file and the old password could unwrap the data key and read the new
/// file. The new Argon2id parameters are `measured` on this computer, but never weaker than the
/// current ones, so a slower computer cannot weaken the vault. `.bak` is rewritten because `write_atomic` copies the old version there, and that old
/// version can still be opened with the old password.
pub fn change_password(
    path: &Path,
    new_password: &str,
    measured: KdfParams,
    vault: &mut Vault,
) -> Result<Option<PathBuf>, VaultError> {
    let params = measured.at_least(vault.params);
    let protection = Protection::from_password(new_password, &params)?;
    let legacy_copy = replace(path, &vault.data, &params, &protection)?;
    vault.params = params;
    vault.protection = protection;
    storage::refresh_backup(path)?;
    Ok(legacy_copy)
}

/// The message shown when a save has just upgraded an older vault.
pub fn upgrade_notice(legacy_copy: &Path) -> String {
    format!(
        "Vault upgraded to format version {FORMAT_VERSION}; the previous version is kept as {} (it still uses the old master password).",
        legacy_copy.display()
    )
}

/// Writes a vault file that does not exist yet, protected by `password`.
fn write_new(
    path: &Path,
    data: &VaultData,
    password: &str,
    params: &KdfParams,
) -> Result<(), VaultError> {
    if path.exists() {
        return Err(VaultError::AlreadyExists(path.to_path_buf()));
    }
    let protection = Protection::from_password(password, params)?;
    storage::write_atomic(path, &seal(data, params, &protection)?)
}

/// Replaces an existing vault file; see `save` for the copy of an older version.
fn replace(
    path: &Path,
    data: &VaultData,
    params: &KdfParams,
    protection: &Protection,
) -> Result<Option<PathBuf>, VaultError> {
    let sealed = seal(data, params, protection)?;
    let legacy_copy = keep_older_copy(path)?;
    storage::write_atomic(path, &sealed)?;
    Ok(legacy_copy)
}

/// If `path` holds a vault of an older version, keeps it as `<path>.v<N>` and returns that path.
/// An existing copy is never overwritten, so it stays the original. A missing or unreadable
/// `path` is not an error here: the write that follows reports real problems.
fn keep_older_copy(path: &Path) -> Result<Option<PathBuf>, VaultError> {
    let Ok(bytes) = std::fs::read(path) else {
        return Ok(None);
    };
    let Some(version) = format::older_version(&bytes) else {
        return Ok(None);
    };
    let copy = storage::with_suffix(path, &format!("v{version}"));
    storage::write_once(&copy, &bytes)?;
    Ok(Some(copy))
}

/// A fresh data nonce is made every time the vault is saved.
fn seal(
    data: &VaultData,
    params: &KdfParams,
    protection: &Protection,
) -> Result<Vec<u8>, VaultError> {
    let mut data_nonce = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut data_nonce);
    let header = Header {
        params: *params,
        salt: protection.salt,
        wrap_nonce: protection.wrap_nonce,
        wrapped_key: protection.wrapped_key,
        data_nonce,
    }
    .to_bytes();

    let json =
        Zeroizing::new(serde_json::to_vec(data).map_err(|e| VaultError::Crypto(e.to_string()))?);
    // The header is used as AAD: it is authenticated even though it is not encrypted.
    let ciphertext = crypto::encrypt(&protection.dek, &data_nonce, &header, &json)?;

    let mut file = header.to_vec();
    file.extend_from_slice(&ciphertext);
    Ok(file)
}

fn unseal(bytes: &[u8], password: &str) -> Result<Vault, VaultError> {
    match format::parse(bytes)? {
        Parsed::Current(header) => {
            let kek = crypto::derive_key(password, &header.salt, &header.params)?;
            let (json, protection) = open_sealed(bytes, &header, &kek, format::VERSION)?;
            vault_from(&json, header.params, protection, format::VERSION)
        }
        Parsed::Previous(version, header) => {
            // Same layout, but the wrapped key authenticates the old version number. The same
            // KEK wraps a new data key for the current one, so the next save needs no password.
            let kek = crypto::derive_key(password, &header.salt, &header.params)?;
            let (json, _) = open_sealed(bytes, &header, &kek, version)?;
            let protection = Protection::wrap_new_key(&kek, &header.params, header.salt)?;
            vault_from(&json, header.params, protection, version)
        }
        Parsed::Legacy(header) => {
            // Version 1: the derived key encrypted the data directly. It becomes the KEK of a
            // new data key, so the next save can write the current version without asking for the password.
            let kek = crypto::derive_key(password, &header.salt, &header.params)?;
            let (header_bytes, ciphertext) = bytes.split_at(format::LEGACY_HEADER_LEN);
            let json = crypto::decrypt(&kek, &header.nonce, header_bytes, ciphertext)?;
            let protection = Protection::wrap_new_key(&kek, &header.params, header.salt)?;
            vault_from(&json, header.params, protection, 1)
        }
    }
}

/// Unwraps the data key of a file whose header says `version` and decrypts its contents.
fn open_sealed(
    bytes: &[u8],
    header: &Header,
    kek: &Key,
    version: u16,
) -> Result<(Zeroizing<Vec<u8>>, Protection), VaultError> {
    let aad = Header::wrap_aad(version, &header.params, &header.salt, &header.wrap_nonce);
    let dek = crypto::unwrap_key(kek, &header.wrap_nonce, &aad, &header.wrapped_key)?;
    let (header_bytes, ciphertext) = bytes.split_at(HEADER_LEN);
    let json = crypto::decrypt(&dek, &header.data_nonce, header_bytes, ciphertext)?;
    let protection = Protection {
        dek,
        salt: header.salt,
        wrap_nonce: header.wrap_nonce,
        wrapped_key: header.wrapped_key,
    };
    Ok((json, protection))
}

fn vault_from(
    json: &[u8],
    params: KdfParams,
    protection: Protection,
    file_version: u16,
) -> Result<Vault, VaultError> {
    let data = serde_json::from_slice(json)
        .map_err(|_| VaultError::InvalidFormat("vault contents cannot be read"))?;
    Ok(Vault {
        params,
        data,
        protection,
        file_version,
    })
}

#[cfg(test)]
mod tests;
