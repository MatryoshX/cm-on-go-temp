// The other pages of the open vault (CP35): change the master password, backup and restore, and
// install to a drive; the Help, About, and question windows; and the single-key shortcuts. Like
// the rest of the window it only draws: what was asked for is returned and done in `view`.

use super::screens::{message_line, primary, InstallForm};
use super::secret::SecretInput;
use super::theme::Palette;
use super::view::Message;
use eframe::egui::{self, Key, RichText};
use std::path::PathBuf;
use zeroize::Zeroizing;

const PAGE_WIDTH: f32 = 460.0;
const DIALOG_WIDTH: f32 = 420.0;
/// Goes away with the web page's folder in CP36, like the icon list (see `icons`).
const FONT_LICENSE: &str = include_str!("../web/assets/fonts/OFL.txt");

#[derive(Default)]
pub struct PasswordForm {
    pub current: SecretInput,
    pub new: SecretInput,
    pub repeat: SecretInput,
    pub suggestion: Option<Zeroizing<String>>,
}

#[derive(Default)]
pub struct BackupForm {
    pub file: Option<PathBuf>,
    pub password: SecretInput,
}

/// What fills the window beside the sidebar. Leaving a page drops what was typed on it.
#[derive(Default)]
pub enum Page {
    #[default]
    Entries,
    Password(Box<PasswordForm>),
    Backup(Box<BackupForm>),
    Install(InstallForm),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Nav {
    Entries,
    Password,
    Backup,
    Install,
}

impl Page {
    pub fn open(nav: Nav) -> Self {
        match nav {
            Nav::Entries => Self::Entries,
            Nav::Password => Self::Password(Box::new(PasswordForm {
                current: SecretInput::focused(),
                ..PasswordForm::default()
            })),
            Nav::Backup => Self::Backup(Box::default()),
            Nav::Install => Self::Install(InstallForm::default()),
        }
    }

    pub fn nav(&self) -> Nav {
        match self {
            Self::Entries => Nav::Entries,
            Self::Password(_) => Nav::Password,
            Self::Backup(_) => Nav::Backup,
            Self::Install(_) => Nav::Install,
        }
    }
}

/// A window over the page: information, or a question before something is replaced.
pub enum Dialog {
    Help,
    About,
    Restore,
    /// The drive or folder as typed.
    Install(String),
    /// The names of the files that still open with the old password.
    OldCopies(Vec<String>),
}

pub enum PageAction {
    Go(Nav),
    Show(Dialog),
    /// The open window was closed or answered "no".
    Dismiss,
    Suggest,
    ChangePassword,
    SaveBackup,
    ChooseBackup,
    AskInstall,
    ChooseFolder,
    Restore,
    Install(String),
    DeleteOldCopies,
}

/// Draws one of the pages other than the entry list.
pub fn show(
    ui: &mut egui::Ui,
    colors: &Palette,
    page: &mut Page,
    message: Option<&Message>,
) -> Option<PageAction> {
    let mut action = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        let margin = ((ui.available_width() - PAGE_WIDTH) / 2.0).max(0.0);
        ui.horizontal(|ui| {
            ui.add_space(margin);
            ui.vertical(|ui| {
                ui.set_width(PAGE_WIDTH.min(ui.available_width()));
                ui.add_space(12.0);
                action = match page {
                    Page::Entries => None,
                    Page::Password(form) => password(ui, colors, form),
                    Page::Backup(form) => backup(ui, colors, form),
                    Page::Install(form) => install(ui, colors, form),
                };
                if let Some(message) = message {
                    message_line(ui, colors, message);
                }
            });
        });
    });
    action
}

fn password(ui: &mut egui::Ui, colors: &Palette, form: &mut PasswordForm) -> Option<PageAction> {
    ui.heading("Change master password");
    let mut entered = form.current.show(ui, "Current master password");
    entered |= form
        .new
        .show(ui, "New master password (at least 12 characters)");
    let mut action = None;
    if ui.button("Suggest a passphrase").clicked() {
        action = Some(PageAction::Suggest);
    }
    if let Some(suggestion) = &form.suggestion {
        ui.label(RichText::new(suggestion.as_str()).monospace().strong());
        ui.weak("Shown in the clear. Write it on paper, then type it in both new boxes.");
    }
    entered |= form.repeat.show(ui, "Repeat the new master password");
    ui.horizontal(|ui| {
        if primary(ui, colors, "Change") || entered {
            action = Some(PageAction::ChangePassword);
        }
        if ui.button("Cancel").clicked() {
            action = Some(PageAction::Go(Nav::Entries));
        }
    });
    action
}

fn backup(ui: &mut egui::Ui, colors: &Palette, form: &mut BackupForm) -> Option<PageAction> {
    let mut action = None;
    ui.heading("Backup and restore");
    ui.label(
        "A backup is an encrypted copy of all your passwords, so keep it apart from the vault. \
         It opens with the master password you have now, even if you change it later.",
    );
    if primary(ui, colors, "Save backup...") {
        action = Some(PageAction::SaveBackup);
    }
    ui.separator();
    ui.strong("Restore a backup");
    ui.label("This replaces the whole vault. The old one is kept beside it.");
    if ui.button("Choose backup file...").clicked() {
        action = Some(PageAction::ChooseBackup);
    }
    match &form.file {
        Some(file) => ui.label(file.display().to_string()),
        None => ui.weak("No file chosen."),
    };
    let entered = form.password.show(ui, "Master password of the backup");
    if ui.button("Restore...").clicked() || entered {
        action = Some(PageAction::Show(Dialog::Restore));
    }
    action
}

fn install(ui: &mut egui::Ui, colors: &Palette, form: &mut InstallForm) -> Option<PageAction> {
    ui.heading("Install to a drive");
    ui.label(
        "Copies this program to a USB drive or folder for any Windows computer; the Windows \
         drive is refused. Your vault is not copied: to bring it, save a backup, then restore \
         it from the program on the drive.",
    );
    let label = ui.label("Drive letter (for example E:) or folder");
    let entered = ui
        .text_edit_singleline(&mut form.target)
        .labelled_by(label.id)
        .lost_focus()
        && ui.input(|input| input.key_pressed(Key::Enter));
    let mut action = None;
    if ui.button("Choose folder...").clicked() {
        action = Some(PageAction::ChooseFolder);
    }
    if primary(ui, colors, "Install...") || entered {
        action = Some(PageAction::AskInstall);
    }
    action
}

/// Draws the open window. Esc and a click outside mean "no".
pub fn dialog(ctx: &egui::Context, colors: &Palette, dialog: &Dialog) -> Option<PageAction> {
    let screen = ctx.content_rect().size();
    let modal = egui::Modal::new(egui::Id::unique("page-dialog")).show(ctx, |ui| {
        ui.set_width(DIALOG_WIDTH.min(screen.x - 48.0));
        egui::ScrollArea::vertical()
            .max_height(screen.y - 80.0)
            .show(ui, |ui| match dialog {
                Dialog::Help => help(ui),
                Dialog::About => about(ui),
                Dialog::Restore => question(
                    ui,
                    colors,
                    "Replace the whole vault?",
                    "The vault is replaced by the backup, and its master password becomes the \
                     backup's. The vault it replaces is kept next to it.",
                    "Replace vault",
                )
                .then_some(PageAction::Restore),
                Dialog::Install(target) => question(
                    ui,
                    colors,
                    &format!("Install to {target}?"),
                    "cm.exe and README.txt are copied there; files with those names are \
                     replaced. Your vault is not copied or changed.",
                    "Install",
                )
                .then(|| PageAction::Install(target.clone())),
                Dialog::OldCopies(names) => question(
                    ui,
                    colors,
                    "Delete old copies?",
                    &format!(
                        "These files beside the vault still open with the old password: {}.",
                        names.join(", ")
                    ),
                    "Delete them",
                )
                .then_some(PageAction::DeleteOldCopies),
            })
            .inner
    });
    let closed = modal.should_close();
    modal.inner.or(closed.then_some(PageAction::Dismiss))
}

/// A heading, a sentence, and two buttons; true for "yes". "No" closes through the frame.
fn question(ui: &mut egui::Ui, colors: &Palette, title: &str, text: &str, yes: &str) -> bool {
    ui.heading(title);
    ui.label(text);
    let mut answer = false;
    ui.horizontal(|ui| {
        answer = primary(ui, colors, yes);
        if ui.button("Cancel").clicked() {
            ui.close();
        }
    });
    answer
}

fn help(ui: &mut egui::Ui) -> Option<PageAction> {
    ui.heading("Help");
    egui::Grid::new("shortcuts").num_columns(2).show(ui, |ui| {
        for (key, what) in [
            ("/", "Search"),
            ("n", "Add an entry"),
            ("g", "Add with the generator"),
            ("c", "Copy the password, PIN, or key of the open entry"),
            ("Esc", "Close, or go back to the entries"),
        ] {
            ui.monospace(key);
            ui.label(what);
            ui.end_row();
        }
    });
    if ui.button("Close").clicked() {
        ui.close();
    }
    None
}

fn about(ui: &mut egui::Ui) -> Option<PageAction> {
    ui.heading("Credential Manager");
    ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
    ui.label("Program: MIT License.");
    ui.label("Window toolkit: egui and eframe (MIT or Apache 2.0).");
    ui.label("Font: Noto Sans JP (SIL Open Font License 1.1).");
    ui.label("Passphrase words: EFF Large Wordlist (CC BY 3.0 US).");
    ui.label("Service icons: Simple Icons (CC0); brands remain their owners' trademarks.");
    ui.collapsing("Font license", |ui| {
        ui.label(FONT_LICENSE);
    });
    if ui.button("Close").clicked() {
        ui.close();
    }
    None
}

#[derive(Debug, PartialEq)]
pub enum Shortcut {
    Search,
    Add,
    Generate,
    Copy,
    /// Esc on a page: back to the entries.
    Leave,
}

/// Reads the shortcut of this frame, if any. The letter is taken out of the input, so that it
/// is not typed into a field that opens because of it. In a text field only Esc counts.
pub fn shortcut(ctx: &egui::Context) -> Option<Shortcut> {
    let typing = ctx.text_edit_focused();
    ctx.input_mut(|input| {
        let modifiers = input.modifiers;
        if modifiers.ctrl || modifiers.alt || modifiers.command {
            return None;
        }
        if input.key_pressed(Key::Escape) {
            return Some(Shortcut::Leave);
        }
        if typing {
            return None;
        }
        let mut found = None;
        input.events.retain(|event| {
            let shortcut = match event {
                egui::Event::Text(text) => match text.as_str() {
                    "/" => Shortcut::Search,
                    "n" => Shortcut::Add,
                    "g" => Shortcut::Generate,
                    "c" => Shortcut::Copy,
                    _ => return true,
                },
                _ => return true,
            };
            found = Some(shortcut);
            false
        });
        found
    })
}
