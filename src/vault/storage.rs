// Vault file storage that is safe against an interrupted process.

use super::VaultError;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// Writes `data` to `path` atomically:
/// 1) write to `<path>.tmp` and make sure it really reaches the disk,
/// 2) copy the old vault (if any) to `<path>.bak`,
/// 3) replace the original with `.tmp` through a rename.
///
/// The original file is never half-written, and the previous version stays in `.bak`.
pub fn write_atomic(path: &Path, data: &[u8]) -> Result<(), VaultError> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir).map_err(VaultError::from_io("create the vault folder"))?;
    }
    let tmp = with_suffix(path, "tmp");
    let result = replace_with_backup(path, &tmp, data);
    if result.is_err() {
        // Failing to remove the temporary file does not matter; the original error is reported.
        let _ = fs::remove_file(&tmp);
    }
    result
}

fn replace_with_backup(path: &Path, tmp: &Path, data: &[u8]) -> Result<(), VaultError> {
    write_synced(tmp, data)?;
    if path.exists() {
        fs::copy(path, with_suffix(path, "bak"))
            .map_err(VaultError::from_io("create the .bak backup"))?;
    }
    fs::rename(tmp, path).map_err(VaultError::from_io("replace the vault file"))
}

fn write_synced(path: &Path, data: &[u8]) -> Result<(), VaultError> {
    let mut file = File::create(path).map_err(VaultError::from_io("create the temporary file"))?;
    file.write_all(data)
        .and_then(|()| file.sync_all())
        .map_err(VaultError::from_io("write the temporary file"))
}

/// Writes `data` to `path` only if nothing is there yet; an existing file is never touched.
/// Returns whether the file was created. A half-written file is removed again.
pub fn write_once(path: &Path, data: &[u8]) -> Result<bool, VaultError> {
    let mut file = match File::options().write(true).create_new(true).open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return Ok(false),
        Err(e) => return Err(VaultError::from_io("create the copy")(e)),
    };
    if let Err(e) = file.write_all(data).and_then(|()| file.sync_all()) {
        drop(file);
        // The original error is reported; a leftover half copy would be mistaken for a good one.
        let _ = fs::remove_file(path);
        return Err(VaultError::from_io("write the copy")(e));
    }
    Ok(true)
}

/// Overwrites `.bak` with the current vault contents (used after the master password changes).
pub fn refresh_backup(path: &Path) -> Result<(), VaultError> {
    fs::copy(path, with_suffix(path, "bak"))
        .map(|_| ())
        .map_err(VaultError::from_io("refresh the .bak backup"))
}

/// "vault.cmv" + "bak" becomes "vault.cmv.bak".
pub(super) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

#[cfg(test)]
mod tests;
