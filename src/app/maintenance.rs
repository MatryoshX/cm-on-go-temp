// Actions on the vault as a whole (master password, old copies, backup, restore) and
// installing the program to a drive.

use super::{AppError, ErrorKind, Session};
use crate::install::{self, Installed};
use crate::master_password;
use crate::vault::{self, VaultError};
use std::path::PathBuf;

/// What a restore did.
pub struct Restored {
    pub entries: usize,
    /// Where the replaced vault was kept, if there was one.
    pub kept: Option<PathBuf>,
}

impl Session {
    /// Changes the master password and returns the file names of the old copies beside the
    /// vault (they still open with the old password). The current password is asked for again
    /// (like `cm passwd`) and checked against the vault file, with the same delay after wrong
    /// attempts as unlocking, so that someone who happens to use the open window cannot change
    /// it.
    pub fn change_password(&mut self, current: &str, new: &str) -> Result<Vec<String>, AppError> {
        self.open()?;
        master_password::check(new)
            .map_err(|why| AppError::invalid(format!("new master password {why}")))?;
        if new == current {
            return Err(AppError::invalid(
                "new master password is the same as the old one",
            ));
        }
        vault::open_throttled(&self.path, current)?;
        let measured = vault::calibrate(self.unlock_target)?;
        let vault = self.unlocked.as_mut().ok_or_else(AppError::locked)?;
        let written = vault::change_password(&self.path, new, measured, vault);
        self.finish_write(written)?;
        Ok(self.old_copy_names())
    }

    /// Deletes the old copies beside the vault and returns how many. No file names are taken
    /// from the caller, so nothing else can be deleted this way.
    pub fn delete_old_copies(&self) -> Result<usize, AppError> {
        self.open()?;
        Ok(vault::delete_old_copies(&self.path)?)
    }

    /// The contents of a backup file for the open vault, and how many entries it holds.
    pub fn backup(&self) -> Result<(Vec<u8>, usize), AppError> {
        let vault = self.open()?;
        Ok((vault::backup(vault)?, vault.data.entries.len()))
    }

    /// For the actions the start screen offers (restore, install): with no vault yet (a new
    /// flash drive) they need nothing; once there is one, they need it open.
    pub fn check_open_or_new(&self) -> Result<(), AppError> {
        if self.unlocked.is_none() && self.vault_exists() {
            return Err(AppError::locked());
        }
        Ok(())
    }

    /// Replaces the vault with a backup and keeps it open. The backup's own master password is
    /// asked for, and becomes the vault's. Nothing is changed unless the backup opens.
    pub fn restore(&mut self, file: &[u8], password: &str) -> Result<Restored, AppError> {
        self.check_open_or_new()?;
        let backup = vault::open_backup(file, password).map_err(|e| match e {
            VaultError::WrongPasswordOrCorrupt => AppError::new(
                ErrorKind::Invalid,
                "wrong password for this backup, or the backup file is corrupt/modified",
            ),
            other => other.into(),
        })?;
        let kept = vault::restore(&self.path, &backup)?;
        let entries = backup.data.entries.len();
        self.unlocked = Some(backup);
        Ok(Restored { entries, kept })
    }

    /// Copies the running program to a drive or folder. It writes files outside the vault
    /// folder, so an existing vault must be open first; the vault is not touched.
    pub fn install(&self, target: &str) -> Result<Installed, AppError> {
        self.check_open_or_new()?;
        Ok(install::install_running(&install::normalize_target(
            target,
        ))?)
    }

    /// The change has already happened, so a folder that cannot be listed is only a warning.
    fn old_copy_names(&mut self) -> Vec<String> {
        match vault::old_copies(&self.path) {
            Ok(copies) => copies
                .iter()
                .filter_map(|copy| copy.file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .collect(),
            Err(e) => {
                self.notices.push(format!("Warning: {e}."));
                Vec::new()
            }
        }
    }
}
