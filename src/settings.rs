// Settings that are not secret: the colour theme and whether minimizing locks. They live in `<vault>.settings`
// next to the vault, not inside the encrypted vault, so the unlock page can already use them.
// A missing or unreadable file means the defaults, and failing to save never blocks the use of
// the vault (for example a read-only USB stick).

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// `System` follows the operating system's light or dark setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Default, Serialize, Deserialize)]
struct Settings {
    #[serde(default)]
    theme: Theme,
    #[serde(default)]
    lock_on_minimize: bool,
}

/// "vault.cmv" becomes "vault.cmv.settings".
fn settings_path(vault: &Path) -> PathBuf {
    let mut name = vault.as_os_str().to_owned();
    name.push(".settings");
    PathBuf::from(name)
}

fn load(vault: &Path) -> Settings {
    fs::read_to_string(settings_path(vault))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save(vault: &Path, settings: &Settings) -> Result<(), String> {
    let text = serde_json::to_string(settings).map_err(|e| e.to_string())?;
    fs::write(settings_path(vault), text).map_err(|e| format!("could not save the setting: {e}"))
}

pub fn load_theme(vault: &Path) -> Theme {
    load(vault).theme
}

pub fn save_theme(vault: &Path, theme: Theme) -> Result<(), String> {
    let mut settings = load(vault);
    settings.theme = theme;
    save(vault, &settings)
}

/// Off unless it was chosen.
pub fn load_lock_on_minimize(vault: &Path) -> bool {
    load(vault).lock_on_minimize
}

pub fn save_lock_on_minimize(vault: &Path, on: bool) -> Result<(), String> {
    let mut settings = load(vault);
    settings.lock_on_minimize = on;
    save(vault, &settings)
}

#[cfg(test)]
mod tests;
