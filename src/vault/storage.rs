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
        fs::create_dir_all(dir).map_err(io_error("membuat folder vault"))?;
    }
    let tmp = with_suffix(path, "tmp");
    let result = write_synced(&tmp, data).and_then(|()| {
        if path.exists() {
            fs::copy(path, with_suffix(path, "bak")).map_err(io_error("membuat cadangan .bak"))?;
        }
        fs::rename(&tmp, path).map_err(io_error("mengganti file vault"))
    });
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

fn write_synced(path: &Path, data: &[u8]) -> Result<(), VaultError> {
    let mut file = File::create(path).map_err(io_error("membuat file sementara"))?;
    file.write_all(data)
        .and_then(|()| file.sync_all())
        .map_err(io_error("menulis file sementara"))
}

/// "vault.cmv" + "bak" menjadi "vault.cmv.bak".
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

pub fn io_error(action: &'static str) -> impl Fn(std::io::Error) -> VaultError {
    move |e| VaultError::Io(format!("gagal {action}: {e}"))
}

#[cfg(test)]
pub fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cm-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tulis_pertama_lalu_timpa_dengan_cadangan() {
        let dir = scratch_dir("storage");
        let path = dir.join("sub").join("vault.cmv");

        write_atomic(&path, b"satu").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"satu");
        assert!(!with_suffix(&path, "bak").exists());

        write_atomic(&path, b"dua").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"dua");
        assert_eq!(fs::read(with_suffix(&path, "bak")).unwrap(), b"satu");
        assert!(!with_suffix(&path, "tmp").exists());

        fs::remove_dir_all(&dir).unwrap();
    }
}
