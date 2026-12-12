// Installing cm onto a drive (CP13.2): copies the running program to the drive (or folder) the
// person names and writes a README.txt beside it. Nothing else is touched: the vault is never
// copied, read, or replaced (to bring passwords along, make a backup and restore it there).
//
// Safety:
// - A drive that holds Windows is refused, so a mistyped letter cannot litter the system drive.
// - Every file is written to a temporary file first, forced to disk, read back and compared
//   with what should be there, and only then renamed over the old one. A full or unplugged
//   drive therefore never leaves a broken `cm.exe` behind, and an older `cm.exe` stays usable
//   until the new one is proven good.
// - There is no free-space check: the standard library cannot ask for it, and a check would
//   need `unsafe` or a new dependency. A full drive is caught by the write itself.
// - The check is a byte comparison, not a checksum: a SHA-256 would need a new dependency, and
//   comparing every byte proves more for a file we hold in memory anyway.

use crate::location;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const PROGRAM_NAME: &str = "cm.exe";
const README_NAME: &str = "README.txt";
const OLD_LAYOUT_DIR: &str = "bin";
const README_TEXT: &str = include_str!("../scripts/usb-readme.txt");

/// Why an installation did not happen: the request cannot be carried out (`Rejected`, nothing
/// was written), or writing to the drive went wrong (`Failed`).
#[derive(Debug)]
pub enum InstallError {
    Rejected(String),
    Failed(String),
}

impl fmt::Display for InstallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::Rejected(message) | Self::Failed(message)) = self;
        f.write_str(message)
    }
}

fn rejected(message: impl Into<String>) -> InstallError {
    InstallError::Rejected(message.into())
}

/// An I/O error with what was being done: "could not <what>: <reason>".
fn failed(what: &'static str) -> impl FnOnce(io::Error) -> InstallError {
    move |e| InstallError::Failed(format!("could not {what}: {e}"))
}

/// What an installation did.
#[derive(Debug)]
pub struct Installed {
    pub program: PathBuf,
    /// A `cm.exe` was already there and has been replaced.
    pub replaced: bool,
    pub kilobytes: usize,
    /// The vault this copy of the program will use, and whether that file exists already.
    pub vault: PathBuf,
    pub vault_found: bool,
    /// The drive also holds a program in `bin\` (the layout of `dist\USB`), left alone.
    pub old_copy: bool,
}

/// "E", "E:" and "E:\" all mean the drive (a bare "E:" would mean the current folder of that
/// drive in Windows); anything else is taken as a folder. Surrounding spaces and quotes (as
/// in a path pasted from Explorer) are dropped.
pub fn normalize_target(input: &str) -> PathBuf {
    let text = input.trim().trim_matches('"').trim();
    let mut chars = text.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some(letter), None, _) | (Some(letter), Some(':'), None)
            if letter.is_ascii_alphabetic() =>
        {
            PathBuf::from(format!("{}:\\", letter.to_ascii_uppercase()))
        }
        _ => PathBuf::from(text),
    }
}

/// Installs the running program (see `install`), taking the system drive from Windows.
pub fn install_running(target: &Path) -> Result<Installed, InstallError> {
    let source =
        std::env::current_exe().map_err(failed("determine where the running program is"))?;
    let system_drive = std::env::var("SystemDrive").ok();
    install(&source, target, system_drive.as_deref())
}

/// Copies `source` to `<target>/cm.exe` and writes `<target>/README.txt`. `system_drive` is
/// the drive that holds Windows (for example "C:"), if known.
pub fn install(
    source: &Path,
    target: &Path,
    system_drive: Option<&str>,
) -> Result<Installed, InstallError> {
    if target.as_os_str().is_empty() {
        return Err(rejected(
            "enter a drive letter (for example E:) or a folder",
        ));
    }
    refuse_system_drive(target, system_drive)?;
    let dir = fs::canonicalize(target).map_err(|_| {
        rejected(format!(
            "{} does not exist or is not ready",
            target.display()
        ))
    })?;
    if !dir.is_dir() {
        return Err(rejected(format!("{} is not a folder", dir.display())));
    }
    // A relative path or a mount point can lead to the system drive only after resolving.
    refuse_system_drive(&dir, system_drive)?;
    if fs::canonicalize(source).is_ok_and(|s| s.parent() == Some(dir.as_path())) {
        return Err(rejected("cm is already running from there"));
    }

    let bytes = fs::read(source).map_err(failed("read the running program"))?;
    let program = dir.join(PROGRAM_NAME);
    let replaced = program.exists();
    write_verified(&program, &bytes)?;
    write_verified(&dir.join(README_NAME), README_TEXT.as_bytes())?;

    let vault = location::vault_path_beside(&program);
    Ok(Installed {
        replaced,
        kilobytes: bytes.len().div_ceil(1024),
        vault_found: vault.is_file(),
        vault,
        old_copy: dir.join(OLD_LAYOUT_DIR).join(PROGRAM_NAME).is_file(),
        program,
    })
}

/// A path for showing to a person: resolving a path in Windows gives the `\\?\E:\...` form,
/// which is correct for the program but confusing to read.
pub fn display_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_string()
}

fn refuse_system_drive(path: &Path, system_drive: Option<&str>) -> Result<(), InstallError> {
    let system = system_drive.and_then(|drive| drive_letter(Path::new(drive)));
    match (drive_letter(path), system) {
        (Some(letter), Some(system)) if letter.eq_ignore_ascii_case(&system) => Err(rejected(
            "that drive holds Windows; install to a USB drive or another drive",
        )),
        _ => Ok(()),
    }
}

/// The drive letter a Windows path starts with (also after the `\\?\` prefix that resolving
/// a path adds), if any.
fn drive_letter(path: &Path) -> Option<char> {
    let text = path.to_string_lossy();
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(letter), Some(':')) if letter.is_ascii_alphabetic() => Some(letter),
        _ => None,
    }
}

/// Writes `bytes` to `path` through a temporary file next to it (see the notes at the top).
fn write_verified(path: &Path, bytes: &[u8]) -> Result<(), InstallError> {
    let mut name = path.as_os_str().to_owned();
    name.push(".tmp");
    let tmp = PathBuf::from(name);
    let result = write_and_compare(&tmp, bytes).and_then(|()| {
        fs::rename(&tmp, path).map_err(failed(
            "replace the file on the drive (is the program running from there? close it first)",
        ))
    });
    if result.is_err() {
        // The first error is the one worth reporting; a leftover temporary file is harmless.
        let _ = fs::remove_file(&tmp);
    }
    result
}

fn write_and_compare(tmp: &Path, bytes: &[u8]) -> Result<(), InstallError> {
    let mut file = File::create(tmp).map_err(failed("create a file on the drive"))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(failed(
            "write to the drive (is it full or write-protected?)",
        ))?;
    drop(file);
    let written = fs::read(tmp).map_err(failed("read the copy back"))?;
    if written != bytes {
        return Err(InstallError::Failed(
            "what reached the drive differs from the program; the drive may be failing".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
