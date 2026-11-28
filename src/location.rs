// Lokasi file vault bawaan, ditentukan dari tempat `cm.exe` berada (bukan dari folder kerja),
// supaya tool tetap menemukan vault-nya walau flashdisk memakai huruf drive berbeda.
//
//   USB:\bin\cm.exe        program
//   USB:\vault\vault.cmv   vault (folder `vault` dibuat otomatis oleh `cm init`)

use std::path::{Path, PathBuf};

const VAULT_DIR: &str = "vault";
const VAULT_FILE: &str = "vault.cmv";

/// Vault bawaan: folder `vault` di sebelah folder tempat program berada.
pub fn default_vault_path() -> Result<PathBuf, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("gagal mengetahui lokasi program (pakai --vault PATH): {e}"))?;
    Ok(vault_path_beside(&exe))
}

/// `<root>/bin/cm.exe` menjadi `<root>/vault/vault.cmv`. Bila program tidak berada di dalam
/// sebuah folder (misalnya langsung di akar drive), vault diletakkan di folder program itu sendiri.
fn vault_path_beside(exe: &Path) -> PathBuf {
    let program_dir = exe.parent().unwrap_or(exe);
    let root = program_dir.parent().unwrap_or(program_dir);
    root.join(VAULT_DIR).join(VAULT_FILE)
}

#[cfg(test)]
mod tests;
