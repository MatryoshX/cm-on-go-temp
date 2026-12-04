// Gradual delay after repeated wrong master passwords.
//
// The first two wrong attempts are free (normal typos). From the third consecutive failure on,
// the next attempt is only accepted after a delay of 2, 4, 8, 16, 32, then 60 seconds.
// The failure count and time are kept in `<vault>.fail` (just two numbers, not secret); a
// successful unlock deletes that record.
//
// Honest note: this only prevents repeated typos and direct guessing through this program.
// Anyone holding a copy of the vault file bypasses our program entirely and can guess offline;
// the only barrier is Argon2id and a strong master password. The `.fail` file can also be
// deleted by anyone who can write to the vault folder.

use super::storage::with_suffix;
use super::VaultError;
use crate::clock;
use std::fs;
use std::path::{Path, PathBuf};

const FREE_FAILURES: u64 = 2;
const MAX_DELAY_SECS: u64 = 60;

fn state_path(vault: &Path) -> PathBuf {
    with_suffix(vault, "fail")
}

/// The delay (seconds) in force after `failures` consecutive wrong attempts.
fn delay_secs(failures: u64) -> u64 {
    if failures <= FREE_FAILURES {
        return 0;
    }
    (1u64 << (failures - FREE_FAILURES).min(6)).min(MAX_DELAY_SECS)
}

/// The number of consecutive failures and the time (seconds since 1970) of the last one. A
/// missing or corrupt file counts as never having failed.
fn read_state(path: &Path) -> (u64, u64) {
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut numbers = text.split_whitespace().map(|n| n.parse().unwrap_or(0));
    (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0))
}

/// Fails with `TooManyAttempts` while a delay is in force. Called before asking for the password.
pub fn check_delay(vault: &Path) -> Result<(), VaultError> {
    check_delay_at(vault, clock::now_unix())
}

fn check_delay_at(vault: &Path, now: u64) -> Result<(), VaultError> {
    let (failures, last) = read_state(&state_path(vault));
    let until = last.saturating_add(delay_secs(failures));
    if now < until {
        // Capped so a computer clock that goes backwards cannot lock the vault for days.
        return Err(VaultError::TooManyAttempts(
            (until - now).min(MAX_DELAY_SECS),
        ));
    }
    Ok(())
}

pub fn record_failure(vault: &Path) {
    record_failure_at(vault, clock::now_unix());
}

fn record_failure_at(vault: &Path, now: u64) {
    let path = state_path(vault);
    let (failures, _) = read_state(&path);
    // Failing to write (for example a read-only USB stick) must not block use.
    let _ = fs::write(path, format!("{} {now}\n", failures.saturating_add(1)));
}

pub fn reset(vault: &Path) {
    // A record that does not exist is not a problem.
    let _ = fs::remove_file(state_path(vault));
}

#[cfg(test)]
mod tests;
