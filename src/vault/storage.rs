// Penyimpanan file vault yang aman terhadap proses terputus.

use super::VaultError;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Menulis `data` ke `path` secara atomik:
/// 1) tulis ke `<path>.tmp` dan pastikan benar-benar sampai ke disk,
/// 2) salin vault lama (jika ada) ke `<path>.bak`,
/// 3) ganti file asli dengan `.tmp` lewat rename.
///
/// File asli tidak pernah setengah tertulis, dan versi sebelumnya tetap ada di `.bak`.
pub fn write_atomic(path: &Path, data: &[u8]) -> Result<(), VaultError> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir).map_err(VaultError::from_io("membuat folder vault"))?;
    }
    let tmp = with_suffix(path, "tmp");
    let result = replace_with_backup(path, &tmp, data);
    if result.is_err() {
        // Gagal menghapus file sementara tidak penting; error aslinya yang dilaporkan.
        let _ = fs::remove_file(&tmp);
    }
    result
}

fn replace_with_backup(path: &Path, tmp: &Path, data: &[u8]) -> Result<(), VaultError> {
    write_synced(tmp, data)?;
    if path.exists() {
        fs::copy(path, with_suffix(path, "bak"))
            .map_err(VaultError::from_io("membuat cadangan .bak"))?;
    }
    fs::rename(tmp, path).map_err(VaultError::from_io("mengganti file vault"))
}

fn write_synced(path: &Path, data: &[u8]) -> Result<(), VaultError> {
    let mut file = File::create(path).map_err(VaultError::from_io("membuat file sementara"))?;
    file.write_all(data)
        .and_then(|()| file.sync_all())
        .map_err(VaultError::from_io("menulis file sementara"))
}

/// Menimpa `.bak` dengan isi vault saat ini (dipakai setelah master password diganti).
pub fn refresh_backup(path: &Path) -> Result<(), VaultError> {
    fs::copy(path, with_suffix(path, "bak"))
        .map(|_| ())
        .map_err(VaultError::from_io("memperbarui cadangan .bak"))
}

/// "vault.cmv" + "bak" menjadi "vault.cmv.bak".
pub(super) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

#[cfg(test)]
mod tests;
