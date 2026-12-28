// The native window (`cm gui`, CP30), drawn with egui. Like the web API it is only a front end:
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
use eframe::egui;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const TITLE: &str = "Credential Manager";

/// Settings for `cm gui`.
pub struct Options {
    /// With no input for this long, the vault is locked and what was typed is discarded.
    pub idle: Duration,
    /// How long before a copied secret is cleared from the clipboard.
    pub clear_after: Duration,
}

/// Opens the window and returns when it is closed. The vault does not have to exist yet.
pub fn run(vault_path: PathBuf, options: &Options) -> Result<(), String> {
    // Held while the window is open, so no other cm saves to this vault in the meantime.
    let _lock = InstanceLock::acquire(&vault_path)?;
    let session = Session::new(
        vault_path,
        Clipboard::system(options.clear_after),
        options.idle,
    );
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
            Ok(Box::new(view::App::new(&creation.egui_ctx, session)))
        }),
    )
    .map_err(|e| format!("could not open the window: {e}"))
}
