// Default vault location, derived from where `cm.exe` lives (not from the working folder), so
// the tool still finds its vault when the USB stick gets a different drive letter.
//
//   USB:\cm.exe            the program (placed there by `cm install`, CP13.2)
//   USB:\bin\cm.exe        or one folder down, in a folder named `bin` (the layout of dist\USB)
//   USB:\vault\vault.cmv   the vault, the same file for both (the folder is created by `cm init`)
//
// Before CP39 the vault was always one folder above the program's, so `Downloads\cm.exe` looked
// outside `Downloads`. A vault still at that old place is reported, never moved or used silently.

use std::path::{Path, PathBuf};

const VAULT_DIR: &str = "vault";
const VAULT_FILE: &str = "vault.cmv";
const PROGRAM_DIR: &str = "bin";

/// Where the vault belongs, and a vault found where versions before 4.3.0 kept it.
pub struct Location {
    pub vault: PathBuf,
    pub old: Option<PathBuf>,
}

impl Location {
    /// A location the user named: no other place is looked at.
    pub fn named(vault: PathBuf) -> Self {
        Self { vault, old: None }
    }

    /// The old vault, when it is the only one: the user has to choose what to do.
    pub fn only_old(&self) -> Option<&Path> {
        self.old.as_deref().filter(|_| !self.vault.is_file())
    }
}

pub fn default_location() -> Result<Location, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("cannot determine the program location (use --vault PATH): {e}"))?;
    Ok(locate(&exe))
}

pub fn locate(exe: &Path) -> Location {
    let vault = vault_path_beside(exe);
    let program_dir = exe.parent().unwrap_or(exe);
    let old = in_vault_dir(program_dir.parent().unwrap_or(program_dir));
    let old = Some(old).filter(|old| *old != vault && old.is_file());
    Location { vault, old }
}

/// `<root>/cm.exe` and `<root>/bin/cm.exe` both become `<root>/vault/vault.cmv`.
pub fn vault_path_beside(exe: &Path) -> PathBuf {
    let program_dir = exe.parent().unwrap_or(exe);
    // Windows treats "Bin" and "bin" as the same folder.
    let in_bin = program_dir
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case(PROGRAM_DIR));
    let root = match program_dir.parent() {
        Some(parent) if in_bin => parent,
        _ => program_dir,
    };
    in_vault_dir(root)
}

fn in_vault_dir(root: &Path) -> PathBuf {
    root.join(VAULT_DIR).join(VAULT_FILE)
}

#[cfg(test)]
mod tests;
