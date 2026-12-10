// Backups (CP13.1): an encrypted copy of the vault made by the application, and restoring it.
//
// A backup file is the vault as it would be saved right now, behind a fixed marker. It is
// protected by the master password the vault has at that moment (a later `passwd` does not
// change a backup that already exists) and has its own data nonce, but no new cryptography:
// the contents are sealed and opened exactly like a vault file. The marker is how `restore`
// tells a backup made by cm from any other file.

use super::{clock, seal, storage, unseal, Vault, VaultError};
use std::fs;
use std::path::{Path, PathBuf};

/// The first bytes of every backup file.
pub const BACKUP_MAGIC: &[u8; 8] = b"CMBACKUP";

/// The backup bytes for `vault`: the marker followed by a sealed vault file. No master password
/// and no Argon2id run are needed.
pub fn backup(vault: &Vault) -> Result<Vec<u8>, VaultError> {
    let mut bytes = BACKUP_MAGIC.to_vec();
    bytes.extend(seal(&vault.data, &vault.params, &vault.protection)?);
    Ok(bytes)
}

/// Writes a backup file that does not exist yet and reads it back to check that what reached
/// the disk is what was meant to be written.
pub fn backup_to_file(path: &Path, vault: &Vault) -> Result<(), VaultError> {
    let bytes = backup(vault)?;
    if !storage::write_once(path, &bytes)? {
        return Err(VaultError::AlreadyExists(path.to_path_buf()));
    }
    let written = fs::read(path).map_err(VaultError::from_io("read the backup back"))?;
    if written != bytes {
        return Err(VaultError::Io(
            "the backup file was not written correctly; do not use it".to_string(),
        ));
    }
    Ok(())
}

/// Opens a backup with the master password it was made with. A wrong password and a damaged
/// file give the same error, as for the vault.
pub fn open_backup(bytes: &[u8], password: &str) -> Result<Vault, VaultError> {
    let vault_bytes = bytes
        .strip_prefix(BACKUP_MAGIC.as_slice())
        .ok_or(VaultError::NotABackup)?;
    unseal(vault_bytes, password)
}

/// Replaces the vault file at `path` with the contents of an opened backup (or creates it if
/// there is none). A vault that is being replaced is first kept, never overwritten, as
/// `<vault>.before-restore-<time>`, and that path is returned. The master password of the vault
/// becomes the one the backup was made with.
pub fn restore(path: &Path, backup: &Vault) -> Result<Option<PathBuf>, VaultError> {
    let sealed = seal(&backup.data, &backup.params, &backup.protection)?;
    let kept = keep_current(path)?;
    storage::write_atomic(path, &sealed)?;
    Ok(kept)
}

fn keep_current(path: &Path) -> Result<Option<PathBuf>, VaultError> {
    if !path.exists() {
        return Ok(None);
    }
    let current = fs::read(path).map_err(VaultError::from_io("read the current vault"))?;
    let name = format!("before-restore-{}", clock::now_unix());
    let copy = storage::with_suffix(path, &name);
    if !storage::write_once(&copy, &current)? {
        return Err(VaultError::AlreadyExists(copy));
    }
    Ok(Some(copy))
}

#[cfg(test)]
mod tests;
