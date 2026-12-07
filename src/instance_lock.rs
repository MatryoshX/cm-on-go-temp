// One cm per vault: stops two programs (two windows, or a window and a command) from saving to
// the same vault file, where the later save would silently overwrite the earlier one.
//
// The lock is the file `<vault>.lock`. On Windows it is opened with share mode 0, which makes
// the operating system refuse every other open of that file for as long as the first handle
// exists. When cm ends in any way (also when it is killed), Windows closes the handle, so there
// is never a stale lock to wait for and no process number to check. That needs no `unsafe`.
//
// Elsewhere (the tests run on Linux) the file is created with `create_new`, so a second holder
// is refused too, but a leftover file after a crash must be removed by hand. Only Windows is a
// target of this program.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

// An antivirus scanner can hold the file for a moment; a few short retries ride that out.
const ATTEMPTS: u32 = 3;
const RETRY_DELAY: Duration = Duration::from_millis(150);

/// Held while a cm may save to the vault; released (and the file removed) when dropped.
pub struct InstanceLock {
    file: Option<File>,
    path: PathBuf,
}

impl InstanceLock {
    /// Takes the lock for `vault`, creating the vault folder if needed (a new USB stick has
    /// none yet). Fails with a message for the user if another cm holds it.
    pub fn acquire(vault: &Path) -> Result<Self, String> {
        let path = lock_path(vault);
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            fs::create_dir_all(dir)
                .map_err(|e| format!("could not create the vault folder: {e}"))?;
        }
        for attempt in 1..=ATTEMPTS {
            match open_exclusive(&path) {
                Ok(file) => {
                    return Ok(Self {
                        file: Some(file),
                        path,
                    })
                }
                Err(e) if is_held(&e) => {
                    if attempt < ATTEMPTS {
                        thread::sleep(RETRY_DELAY);
                    }
                }
                Err(e) => {
                    return Err(format!(
                        "could not create the lock file {}: {e}",
                        path.display()
                    ))
                }
            }
        }
        Err(format!(
            "the vault is already open in another cm window or command ({}); close it first",
            vault.display()
        ))
    }
}

impl Drop for InstanceLock {
    fn drop(&mut self) {
        // The handle must be closed before Windows allows the file to be removed. If another cm
        // has already taken the lock in between, the removal fails, which is the right outcome.
        drop(self.file.take());
        let _ = fs::remove_file(&self.path);
    }
}

/// "vault.cmv" becomes "vault.cmv.lock".
fn lock_path(vault: &Path) -> PathBuf {
    let mut name = vault.as_os_str().to_owned();
    name.push(".lock");
    PathBuf::from(name)
}

#[cfg(windows)]
fn open_exclusive(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(0)
        .open(path)
}

#[cfg(not(windows))]
fn open_exclusive(path: &Path) -> io::Result<File> {
    File::options().write(true).create_new(true).open(path)
}

/// Whether the error means "someone else holds the lock" (as opposed to a real problem such as
/// a read-only stick). Windows errors: 5 access denied (file being deleted by the previous
/// holder), 32 sharing violation, 33 lock violation.
#[cfg(windows)]
fn is_held(error: &io::Error) -> bool {
    matches!(error.raw_os_error(), Some(5 | 32 | 33))
}

#[cfg(not(windows))]
fn is_held(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::AlreadyExists
}

#[cfg(test)]
mod tests;
