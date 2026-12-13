// The window shell: shows the web UI in a browser window of its own and starts cm without a
// console window. It is separate from `web` on purpose (ROADMAP-V2, section 2): the window can
// later be replaced (for example by an embedded WebView) without touching the server, the API,
// or the vault.
//
// The window is a browser in "app mode" (`--app=URL`): no tabs and no address bar. Brave is tried
// first, then Edge (part of Windows 11, so a computer without Brave still gets a window). If
// neither is found, the address opens as a tab in the default browser, unless a clean profile was
// asked for (that needs an app-mode browser).

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

const EDGE: &str = r"Microsoft\Edge\Application\msedge.exe";
const BRAVE: &str = r"BraveSoftware\Brave-Browser\Application\brave.exe";

/// An opened window. With a clean profile, its temporary folder is deleted when this is dropped.
pub struct Window {
    profile: Option<PathBuf>,
}

impl Drop for Window {
    fn drop(&mut self) {
        if let Some(dir) = &self.profile {
            remove_profile(dir);
        }
    }
}

/// Opens `url` in a window. With `clean_profile`, the browser gets a temporary, empty profile:
/// none of your browser's extensions, saved logins, or history are loaded into the window.
/// Returns `None` if no window could be opened; the caller then shows the address.
pub fn open(url: &str, clean_profile: bool) -> Option<Window> {
    if !cfg!(windows) {
        return None;
    }
    let profile = clean_profile.then(profile_dir);
    let args = app_args(url, profile.as_deref());
    let launched = installed_browsers()
        .into_iter()
        .any(|exe| Command::new(exe).args(&args).spawn().is_ok());
    if launched {
        return Some(Window { profile });
    }
    // `rundll32` takes the address as an argument (not through a shell), so it has no command
    // injection risk.
    let tab_opened = !clean_profile
        && Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .is_ok();
    tab_opened.then_some(Window { profile: None })
}

/// Starts cm again with `args`, without a console window and independent of this process, so
/// that a double-click leaves no black window behind.
#[cfg(windows)]
pub fn spawn_hidden(args: &[OsString]) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Stdio;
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

fn installed_browsers() -> Vec<PathBuf> {
    let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
    browser_candidates(
        env("ProgramFiles"),
        env("ProgramFiles(x86)"),
        env("LocalAppData"),
    )
    .into_iter()
    .filter(|exe| exe.is_file())
    .collect()
}

/// Where Brave and Edge usually live, in the order they are tried.
fn browser_candidates(
    program_files: Option<PathBuf>,
    program_files_x86: Option<PathBuf>,
    local_app_data: Option<PathBuf>,
) -> Vec<PathBuf> {
    let brave = [&program_files, &program_files_x86, &local_app_data]
        .into_iter()
        .flatten()
        .map(|root| root.join(BRAVE));
    let edge = [&program_files_x86, &program_files]
        .into_iter()
        .flatten()
        .map(|root| root.join(EDGE));
    brave.chain(edge).collect()
}

fn app_args(url: &str, profile: Option<&Path>) -> Vec<OsString> {
    let mut args = vec![OsString::from(format!("--app={url}"))];
    if let Some(dir) = profile {
        let mut flag = OsString::from("--user-data-dir=");
        flag.push(dir);
        args.push(flag);
        args.push("--no-first-run".into());
        args.push("--no-default-browser-check".into());
        // A new profile can sign in to the Windows account by itself; sync must stay off so no
        // browsing data is copied into (or out of) this temporary profile.
        args.push("--disable-sync".into());
        args.push("--disable-extensions".into());
    }
    args
}

fn profile_dir() -> PathBuf {
    std::env::temp_dir().join(format!("cm-profile-{}", std::process::id()))
}

/// The browser may still be shutting down, so the removal is retried briefly. A folder that
/// stays behind holds no secret and is safe to delete by hand.
fn remove_profile(dir: &Path) {
    for _ in 0..5 {
        if fs::remove_dir_all(dir).is_ok() || !dir.exists() {
            return;
        }
        thread::sleep(Duration::from_millis(200));
    }
}

#[cfg(test)]
mod tests;
