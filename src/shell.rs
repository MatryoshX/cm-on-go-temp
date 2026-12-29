// Starts cm without a console window, so a double-click leaves only the application window.

use std::ffi::OsString;

/// Starts cm again with `args`, without a console window and independent of this process.
#[cfg(windows)]
pub fn spawn_hidden(args: &[OsString]) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let exe = std::env::current_exe()
        .map_err(|e| format!("cannot determine the program location: {e}"))?;
    Command::new(exe)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(drop)
        .map_err(|e| format!("could not start the application: {e}"))
}

#[cfg(not(windows))]
pub fn spawn_hidden(_args: &[OsString]) -> Result<(), String> {
    Err(
        "the application window is only available on Windows; see `cm --help` for the commands"
            .to_string(),
    )
}
