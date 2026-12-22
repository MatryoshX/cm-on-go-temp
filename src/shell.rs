// The window shell: shows the web UI in a browser window of its own and starts cm without a
// console window. It is separate from `web` on purpose (ROADMAP-V2, section 2): the window can
// later be replaced (for example by an embedded WebView) without touching the server, the API,
// or the vault.
//
// The window is a browser in "app mode" (`--app=URL`): no tabs and no address bar. Brave is tried
// first, then Edge (part of Windows 11, so a computer without Brave still gets a window). If
// neither is found, the address opens as a tab in the default browser (a clean profile needs one of
// the two).

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::instance_lock::InstanceLock;

const PROFILE_PREFIX: &str = "cm-profile-";

const EDGE: &str = r"Microsoft\Edge\Application\msedge.exe";
const BRAVE: &str = r"BraveSoftware\Brave-Browser\Application\brave.exe";

/// An opened window. With a clean profile, its temporary folder is deleted when this is dropped.
pub struct Window {
    profile: Option<PathBuf>,
    /// Tells a later cm that the profile folder is still in use.
    _lock: Option<InstanceLock>,
}

impl Window {
    /// Whether the window has its own empty profile.
    pub fn is_clean(&self) -> bool {
        self.profile.is_some()
    }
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
    let temp = std::env::temp_dir();
    sweep_profiles(&temp);
    let profile =
        clean_profile.then(|| temp.join(format!("{PROFILE_PREFIX}{}", std::process::id())));
    let lock = match &profile {
        Some(dir) => Some(InstanceLock::acquire(dir).ok()?),
        None => None,
    };
    let args = app_args(url, profile.as_deref());
    let launched = installed_browsers()
        .into_iter()
        .any(|exe| Command::new(exe).args(&args).spawn().is_ok());
    if launched {
        return Some(Window {
            profile,
            _lock: lock,
        });
    }
    // A tab even if a clean profile was wanted: after a double-click there is no terminal to
    // show the address in. `rundll32` takes the address as an argument (not through a shell), so
    // it has no command injection risk.
    Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn()
        .ok()
        .map(|_| Window {
            profile: None,
            _lock: None,
        })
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

/// Removes profile folders left behind by an earlier cm: one that was killed, or stopped while
/// its window was still open. A folder whose lock is held belongs to a running cm and stays.
fn sweep_profiles(temp: &Path) {
    let Ok(items) = fs::read_dir(temp) else {
        return;
    };
    for item in items.flatten() {
        let is_profile = item
            .file_name()
            .to_str()
            .is_some_and(|name| name.starts_with(PROFILE_PREFIX))
            && item.file_type().is_ok_and(|kind| kind.is_dir());
        if !is_profile {
            continue;
        }
        if let Ok(_lock) = InstanceLock::acquire(&item.path()) {
            let _ = fs::remove_dir_all(item.path());
        }
    }
}

/// The browser may still be shutting down, so the removal is retried briefly. A folder that
/// stays behind is removed by `sweep_profiles` the next time a window is opened.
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
