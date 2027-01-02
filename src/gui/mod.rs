// The native window (CP30), drawn with egui. It is only a front end:
// it turns clicks into `app::Session` calls and shows the results.
//
// - `view`    : the window's state and what each click does.
// - `screens` : what each screen looks like while the vault is closed.
// - `browse`  : the open vault (sidebar and entry list).
// - `detail`  : one entry, in a floating window over the list.
// - `form`    : adding and editing an entry; `picker` chooses its icon.
// - `generate_panel` : the password and PIN generator in the form; `spin` is its number box.
// - `pages`   : password change, backup, install, Help, About, and the shortcuts.
// - `icons`   : the embedded pictures.
// - `worker`  : slow calls (Argon2id, writing to a drive) run off the window's thread.
// - `idle`    : the automatic lock.
// - `theme`   : the Glacier colours and the embedded font.
//
// No web engine, no server, and no port. eframe is built without persistence, so the window
// writes no files of its own.

mod browse;
mod detail;
mod form;
mod generate_panel;
mod icons;
mod idle;
mod pages;
mod picker;
mod screens;
mod secret;
mod spin;
mod theme;
mod view;
mod worker;

use crate::app::Session;
use crate::clipboard::Clipboard;
use crate::instance_lock::InstanceLock;
use crate::location::Location;
use eframe::egui;
use std::sync::Arc;
use std::time::Duration;

const TITLE: &str = "Credential Manager";

/// Settings for the window.
pub struct Options {
    /// With no input for this long, the vault is locked and what was typed is discarded.
    pub idle: Duration,
    /// How long before a copied secret is cleared from the clipboard.
    pub clear_after: Duration,
}

/// Tells why the window could not open, when there is no terminal to print it in.
pub fn show_error(message: &str) {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(TITLE)
        .set_description(message)
        .show();
}

/// What is shown when the program stops because of its own mistake. It names only the place in
/// the program: the panic's message could quote what was being worked on.
fn crash_text(place: Option<(&str, u32)>) -> String {
    let place = place.map_or_else(String::new, |(file, line)| {
        let name = file.rsplit(['/', '\\']).next().unwrap_or_default();
        format!(" (at {name}, line {line})")
    });
    format!(
        "Credential Manager met an internal error and has to close{place}. What was not saved \
         is lost. If you had just copied a secret, it may still be on the clipboard: copy \
         something else over it."
    )
}

/// Replaces the default report, which prints the panic's message, for as long as the program
/// runs. The release build aborts right after this.
fn report_crashes() {
    std::panic::set_hook(Box::new(|info| {
        let text = crash_text(info.location().map(|at| (at.file(), at.line())));
        // On its own thread, so the box does not run inside the window's broken event loop.
        let _ = std::thread::spawn(move || show_error(&text)).join();
    }));
}

/// Opens the window and returns when it is closed. The vault does not have to exist yet.
pub fn run(location: Location, options: &Options) -> Result<(), String> {
    report_crashes();
    // For checking the message by hand; not in the release build.
    #[cfg(debug_assertions)]
    assert!(std::env::var_os("CM_TEST_CRASH").is_none(), "test crash");
    let only_old = location.only_old().map(|old| old.to_path_buf());
    // Held while the window is open, so no other cm saves to this vault in the meantime. With
    // only an old vault, it is taken when the user has chosen.
    let lock = match only_old {
        Some(_) => None,
        None => Some(InstanceLock::acquire(&location.vault)?),
    };
    // With only an old vault the session starts there, so its theme is used while asking.
    let start = only_old.clone().unwrap_or_else(|| location.vault.clone());
    let session = Session::new(start, Clipboard::system(options.clear_after), options.idle);
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_inner_size([880.0, 640.0])
            .with_min_inner_size([420.0, 480.0])
            // Empty: the system's default icon instead of egui's logo.
            .with_icon(Arc::new(egui::IconData::default())),
        ..Default::default()
    };
    eframe::run_native(
        TITLE,
        native,
        Box::new(|creation| {
            theme::install(&creation.egui_ctx);
            let mut app = view::App::new(&creation.egui_ctx, session);
            app.set_location(location, lock);
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| format!("could not open the window: {e}"))
}

#[cfg(test)]
mod tests;
