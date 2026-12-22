// Copies of the vault that a password change leaves behind (CP27).
//
// `save` keeps an older format as `<vault>.v<N>` and `restore` keeps the replaced vault as
// `<vault>.before-restore-<time>`. Neither is rewritten later, so both still open with the
// master password of that time. Only files with exactly these names beside the vault are
// touched; `.bak` is rewritten by `change_password` itself.

use super::VaultError;
use std::fs;
use std::path::{Path, PathBuf};

/// The old copies beside the vault at `path`, sorted by name.
pub fn old_copies(path: &Path) -> Result<Vec<PathBuf>, VaultError> {
    let Some(vault_name) = path.file_name().and_then(|name| name.to_str()) else {
        return Ok(Vec::new());
    };
    let folder = match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    let mut copies = Vec::new();
    for item in fs::read_dir(folder).map_err(VaultError::from_io("list the vault folder"))? {
        let item = item.map_err(VaultError::from_io("list the vault folder"))?;
        let name = item.file_name();
        let is_copy = name
            .to_str()
            .and_then(|name| name.strip_prefix(vault_name))
            .is_some_and(is_copy_suffix);
        if is_copy && item.path().is_file() {
            copies.push(path.with_file_name(name));
        }
    }
    copies.sort();
    Ok(copies)
}

/// Deletes the old copies and returns how many there were. The files are removed, not
/// overwritten: on a flash drive their bytes may stay recoverable.
pub fn delete_old_copies(path: &Path) -> Result<usize, VaultError> {
    let copies = old_copies(path)?;
    for copy in &copies {
        fs::remove_file(copy).map_err(VaultError::from_io("delete an old copy"))?;
    }
    Ok(copies.len())
}

fn is_copy_suffix(suffix: &str) -> bool {
    suffix
        .strip_prefix(".v")
        .or_else(|| suffix.strip_prefix(".before-restore-"))
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests;
