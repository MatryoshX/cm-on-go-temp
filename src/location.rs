// Default vault location, derived from where `cm.exe` lives (not from the working folder), so
// the tool still finds its vault when the USB stick gets a different drive letter.
//
//   USB:\cm.exe            the program (placed there by `cm install`, CP13.2)
//   USB:\bin\cm.exe        or one folder down (the layout of dist\USB from CP4)
//   USB:\vault\vault.cmv   the vault, the same file for both (the folder is created by `cm init`)

use std::path::{Path, PathBuf};

const VAULT_DIR: &str = "vault";
const VAULT_FILE: &str = "vault.cmv";

/// Default vault: the `vault` folder next to the folder the program lives in.
pub fn default_vault_path() -> Result<PathBuf, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("cannot determine the program location (use --vault PATH): {e}"))?;
    Ok(vault_path_beside(&exe))
}

/// `<root>/bin/cm.exe` becomes `<root>/vault/vault.cmv`. If the program is not inside a folder
/// (for example directly at the drive root), the vault goes in the program's own folder.
pub fn vault_path_beside(exe: &Path) -> PathBuf {
    let program_dir = exe.parent().unwrap_or(exe);
    let root = program_dir.parent().unwrap_or(program_dir);
    root.join(VAULT_DIR).join(VAULT_FILE)
}

#[cfg(test)]
mod tests;
