// The application layer (CP29): everything a user can do with cm, as typed Rust calls. A
// front end (the web API, and the native window from CP30 on) only translates its input into
// these calls and shows the results; it holds no rules of its own.
//
// About secrets:
// - The master password is only used to open or create the vault (and to check it again before
//   changing it); it is not kept. The open vault holds the random data key, so saving needs
//   neither the password nor a new Argon2id run (vault format version 2).
// - Error messages never contain what was entered.
//
// Warnings that must not fail an operation (the clipboard could not be cleared, an old vault
// was upgraded) are collected as notices. Each front end shows them in its own way.

mod entries;
mod error;
mod generate;
mod maintenance;

pub use entries::{EntryEdit, NewEntry, Secret, SecretEdit};
pub use error::AppError;
pub use generate::{generate_password, generate_pin, Generated};
pub use maintenance::Restored;

use crate::clipboard::Clipboard;
use crate::master_password;
use crate::settings::{self, Theme};
use crate::vault::{self, Vault, VaultError};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub struct Session {
    path: PathBuf,
    unlocked: Option<Vault>,
    clipboard: Clipboard,
    idle: Duration,
    /// How long opening a newly created vault should take (tests make it tiny).
    pub(crate) unlock_target: Duration,
    notices: Vec<String>,
}

impl Session {
    /// `idle` is how long the front end may stay unused before it must lock. The session only
    /// keeps the value; watching the time is the front end's job.
    pub fn new(path: PathBuf, clipboard: Clipboard, idle: Duration) -> Self {
        Self {
            path,
            unlocked: None,
            clipboard,
            idle,
            unlock_target: vault::UNLOCK_TARGET,
            notices: Vec::new(),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Changes which vault file is meant; only while none is open.
    pub fn use_vault(&mut self, path: PathBuf) {
        self.lock_keeping_clipboard();
        self.path = path;
    }

    pub fn vault_exists(&self) -> bool {
        self.path.exists()
    }

    pub fn idle(&self) -> Duration {
        self.idle
    }

    /// The theme needs no open vault: the unlock screen uses it too.
    pub fn theme(&self) -> Theme {
        settings::load_theme(&self.path)
    }

    pub fn set_theme(&self, theme: Theme) -> Result<(), AppError> {
        settings::save_theme(&self.path, theme).map_err(AppError::new)
    }

    pub fn lock_on_minimize(&self) -> bool {
        settings::load_lock_on_minimize(&self.path)
    }

    pub fn set_lock_on_minimize(&self, on: bool) -> Result<(), AppError> {
        settings::save_lock_on_minimize(&self.path, on).map_err(AppError::new)
    }

    /// Opens the vault file and keeps it open. Returns the number of entries.
    pub fn unlock(&mut self, password: &str) -> Result<usize, AppError> {
        let vault = vault::open_throttled(&self.path, password)?;
        let count = vault.data.entries.len();
        self.unlocked = Some(vault);
        Ok(count)
    }

    /// Creates the vault when there is none yet, with Argon2id parameters measured on this
    /// computer, and opens it. Like `cm init`, this should run in the release build: the
    /// measurement reflects the speed of the running program.
    pub fn create(&mut self, password: &str) -> Result<usize, AppError> {
        master_password::check(password)
            .map_err(|why| AppError::new(format!("master password {why}")))?;
        if self.vault_exists() {
            return Err(AppError::new("a vault already exists"));
        }
        let params = vault::calibrate(self.unlock_target)?;
        vault::create(&self.path, password, params)?;
        self.unlock(password)
    }

    /// Locks: the vault and its data key are dropped (overwritten with zeros), and the
    /// clipboard is cleared.
    pub fn lock(&mut self) {
        self.lock_keeping_clipboard();
        let cleared = self.clipboard.clear_now();
        self.note_clear(cleared);
    }

    /// Locks, but leaves a copied secret until its time is up: for minimizing the window to
    /// paste into another program.
    pub fn lock_keeping_clipboard(&mut self) {
        self.unlocked = None;
    }

    /// Clears the clipboard if its time has come.
    pub fn tick(&mut self, now: Instant) {
        let cleared = self.clipboard.clear_if_due(now);
        self.note_clear(cleared);
    }

    /// When the clipboard must be cleared next.
    pub fn clipboard_due(&self) -> Option<Instant> {
        self.clipboard.due()
    }

    /// How long a copied secret stays on the clipboard.
    pub fn clear_after(&self) -> Duration {
        self.clipboard.clear_after()
    }

    /// The warnings collected since the last call.
    pub fn take_notices(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notices)
    }

    /// For a front end that must refuse a locked session before it looks at its own input.
    pub fn check_unlocked(&self) -> Result<(), AppError> {
        self.open().map(drop)
    }

    fn open(&self) -> Result<&Vault, AppError> {
        self.unlocked.as_ref().ok_or_else(AppError::locked)
    }

    fn note_clear(&mut self, cleared: Result<bool, String>) {
        if let Err(e) = cleared {
            self.notices
                .push(format!("Warning: {e}. Clear the clipboard yourself."));
        }
    }

    /// Follows up on a write of the open vault. If it failed, what is in memory (contents or
    /// keys) may differ from the file, so the session is locked and the user reopens from disk.
    fn finish_write(
        &mut self,
        written: Result<Option<PathBuf>, VaultError>,
    ) -> Result<(), AppError> {
        match written {
            Ok(legacy_copy) => {
                if let Some(copy) = legacy_copy {
                    self.notices.push(vault::upgrade_notice(&copy));
                }
                Ok(())
            }
            Err(e) => {
                self.lock();
                Err(AppError::new(format!(
                    "{e}; vault locked again, reopen it to check its contents"
                )))
            }
        }
    }
}

#[cfg(test)]
mod tests;
