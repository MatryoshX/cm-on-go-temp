// The other pages of the open vault (CP35): change the master password, backup and restore, and
// install to a drive; the Help, About, and question windows; and the single-key shortcuts. Like
// the rest of the window it only draws: what was asked for is returned and done in `view`.

use super::screens::{danger, just_opened, message_line, modal, primary, InstallForm};
use super::secret::SecretInput;
use super::theme::Palette;
use super::view::Message;
use eframe::egui::{self, CornerRadius, Frame, Key, RichText, Stroke};
use std::path::PathBuf;
use zeroize::Zeroizing;

/// The space between the sidebar's panel and what a page shows.
pub const INDENT: f32 = 12.0;
const MAIN_WIDTH: f32 = 460.0;
const SIDE_WIDTH: f32 = 320.0;
const MIN_SIDE_WIDTH: f32 = 240.0;
const BACKUP_WIDTH: f32 = 420.0;
const GAP: f32 = 24.0;
/// Below this, the second column goes under the first.
const MIN_TWO_COLUMNS: f32 = 600.0;
const DIALOG_WIDTH: f32 = 420.0;
const FONT_LICENSE: &str = include_str!("assets/OFL.txt");

#[derive(Default)]
pub struct PasswordForm {
    pub current: SecretInput,
    pub new: SecretInput,
    pub repeat: SecretInput,
    pub suggestion: Option<Zeroizing<String>>,
}

impl PasswordForm {
    pub fn has_input(&self) -> bool {
        [&self.current, &self.new, &self.repeat]
            .iter()
            .any(|field| !field.is_empty())
    }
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
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(INDENT);
                ui.vertical(|ui| {
                    ui.add_space(12.0);
                    action = match page {
                        Page::Entries => None,
                        Page::Password(form) => password_page(ui, colors, form),
                        Page::Backup(form) => backup_page(ui, colors, form),
                        Page::Install(form) => install_page(ui, colors, form),
                    };
                    if let Some(message) = message {
                        message_line(ui, colors, message);
                    }
                });
            });
        });
    action
}

/// The widths of a page's two columns in `available` width, or `None` when they are stacked.
/// With `equal`, both are forms; otherwise the second is a narrower note.
fn split(available: f32, equal: bool) -> Option<(f32, f32)> {
    if available < MIN_TWO_COLUMNS {
        return None;
    }
    let room = available - GAP;
    Some(if equal {
        let half = (room / 2.0).min(BACKUP_WIDTH);
        (half, half)
    } else {
        let side = (room * 0.4).clamp(MIN_SIDE_WIDTH, SIDE_WIDTH);
        ((room - side).min(MAIN_WIDTH), side)
    })
}

/// Two columns from the left, or one under the other in a narrow window.
fn columns(
    ui: &mut egui::Ui,
    equal: bool,
    first: impl FnOnce(&mut egui::Ui) -> Option<PageAction>,
    second: impl FnOnce(&mut egui::Ui) -> Option<PageAction>,
) -> Option<PageAction> {
    // What is left of the indent on the right too.
    let available = ui.available_width() - INDENT;
    let Some((left, right)) = split(available, equal) else {
        ui.set_width(MAIN_WIDTH.min(available));
        let chosen = first(ui);
        ui.add_space(GAP);
        return second(ui).or(chosen);
    };
    ui.horizontal_top(|ui| {
        let usual = ui.spacing().item_spacing.x;
        ui.spacing_mut().item_spacing.x = GAP;
        let chosen = column(ui, left, usual, first);
        column(ui, right, usual, second).or(chosen)
    })
    .inner
}

fn column(
    ui: &mut egui::Ui,
    width: f32,
    spacing: f32,
    add: impl FnOnce(&mut egui::Ui) -> Option<PageAction>,
) -> Option<PageAction> {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.x = spacing;
        add(ui)
    })
    .inner
}

/// A framed side column: a title and one line per point.
fn note(ui: &mut egui::Ui, colors: &Palette, title: &str, points: &[&str]) {
    Frame::new()
        .fill(colors.surface)
        .stroke(Stroke::new(1.0, colors.line))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.strong(title);
            for point in points {
                ui.label(format!("\u{2022} {point}"));
            }
        });
}

fn password_page(
    ui: &mut egui::Ui,
    colors: &Palette,
    form: &mut PasswordForm,
) -> Option<PageAction> {
    columns(
        ui,
        false,
        |ui| password(ui, colors, form),
        |ui| {
            note(
                ui,
                colors,
                "A new master password is refused if it",
                &[
                    "is shorter than 12 characters",
                    "uses fewer than 6 different characters",
                    "is only numbers, or one short piece repeated",
                    "is mostly a common word or a keyboard or alphabet sequence",
                    "is one word followed by numbers or symbols, under 20 characters",
                ],
            );
            note(
                ui,
                colors,
                "Older copies",
                &[
                    "The vault and its .bak file move to the new password.",
                    "Other old copies beside the vault are listed, and you can delete them.",
                    "Backups and copies kept elsewhere still open with the old password.",
                ],
            );
            None
        },
    )
}

fn backup_page(ui: &mut egui::Ui, colors: &Palette, form: &mut BackupForm) -> Option<PageAction> {
    columns(ui, true, |ui| backup(ui, colors), |ui| restore(ui, form))
}

fn install_page(ui: &mut egui::Ui, colors: &Palette, form: &mut InstallForm) -> Option<PageAction> {
    columns(
        ui,
        false,
        |ui| install(ui, colors, form),
        |ui| {
            note(
                ui,
                colors,
                "Copied",
                &[
                    "cm.exe (this program)",
                    "README.txt",
                    "Files with these names are replaced.",
                ],
            );
            note(
                ui,
                colors,
                "Not copied",
                &["Your vault", "Your backups", "Your settings"],
            );
            None
        },
    )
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

fn backup(ui: &mut egui::Ui, colors: &Palette) -> Option<PageAction> {
    let mut action = None;
    ui.heading("Backup");
    ui.label(
        "A backup is an encrypted copy of all your passwords, so keep it apart from the vault. \
         It opens with the master password you have now, even if you change it later.",
    );
    if primary(ui, colors, "Save backup...") {
        action = Some(PageAction::SaveBackup);
    }
    action
}

fn restore(ui: &mut egui::Ui, form: &mut BackupForm) -> Option<PageAction> {
    let mut action = None;
    ui.heading("Restore");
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
    let fresh = just_opened(ctx, "page-dialog");
    let window = modal(ctx, "page-dialog").show(ctx, |ui| {
        ui.set_width(DIALOG_WIDTH.min(screen.x - 80.0));
        let mut scroll = egui::ScrollArea::vertical().max_height(screen.y - 108.0);
        if fresh {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        scroll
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
                    true,
                )
                .then_some(PageAction::Restore),
                Dialog::Install(target) => question(
                    ui,
                    colors,
                    &format!("Install to {target}?"),
                    "cm.exe and README.txt are copied there; files with those names are \
                     replaced. Your vault is not copied or changed.",
                    "Install",
                    false,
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
                    true,
                )
                .then_some(PageAction::DeleteOldCopies),
            })
            .inner
    });
    let closed = window.should_close();
    window.inner.or(closed.then_some(PageAction::Dismiss))
}

/// A heading, a sentence, and two buttons; true for "yes". "No" closes through the frame.
fn question(
    ui: &mut egui::Ui,
    colors: &Palette,
    title: &str,
    text: &str,
    yes: &str,
    dangerous: bool,
) -> bool {
    ui.heading(title);
    ui.label(text);
    let mut answer = false;
    ui.horizontal(|ui| {
        answer = if dangerous {
            danger(ui, colors, yes)
        } else {
            primary(ui, colors, yes)
        };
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
    ui.label("Fonts: Atkinson Hyperlegible Next and Mono, IBM Plex Sans JP (as CM Sans JP), BIZ UDPGothic (SIL OFL 1.1).");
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

#[cfg(test)]
mod tests;
