// What the screens look like. They change only their own form fields; anything that touches
// the vault, a file, or another screen is returned as an `Action`.

use super::browse::{self, Browser};
use super::detail::DetailAction;
use super::form::FormAction;
use super::icons::{self, Glyph};
use super::pages::{Page, PageAction};
use super::secret::SecretInput;
use super::theme::Palette;
use super::view::Message;
use crate::app::Secret;
use crate::install::{self, Installed};
use crate::settings::Theme;
use eframe::egui::{self, Button, Response, RichText, Role, Sense, WidgetInfo};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

const COLUMN_WIDTH: f32 = 400.0;

#[derive(Default)]
pub struct CreateForm {
    pub password: SecretInput,
    pub repeat: SecretInput,
    /// A suggested passphrase, shown in the clear until it has been typed.
    pub suggestion: Option<Zeroizing<String>>,
}

#[derive(Default)]
pub struct RestoreForm {
    pub file: Option<PathBuf>,
    pub password: SecretInput,
}

#[derive(Default)]
pub struct InstallForm {
    pub target: String,
}

/// The vault paths the closed-vault screens name, in full.
pub struct Places {
    pub vault: PathBuf,
    /// A second vault at the old location, which is not used.
    pub unused: Option<PathBuf>,
}

impl Places {
    pub fn new(vault: &Path, unused: Option<&Path>) -> Self {
        // A relative --vault is shown from the working folder.
        let full = |path: &Path| std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        Self {
            vault: full(vault),
            unused: unused.map(full),
        }
    }
}

pub enum Screen {
    /// Only a vault at the old location: use it, or start one at the new location.
    Found(PathBuf),
    /// No vault yet: create one, restore a backup, or install to a drive.
    Start,
    Unlock(SecretInput),
    Create(CreateForm),
    Restore(RestoreForm),
    Install(InstallForm),
    Unlocked(Browser),
}

impl Screen {
    pub fn home(vault_exists: bool) -> Self {
        if vault_exists {
            Self::Unlock(SecretInput::focused())
        } else {
            Self::Start
        }
    }

    /// Whether there is anything the automatic lock has to discard.
    pub fn holds_something(&self) -> bool {
        match self {
            Self::Start | Self::Found(_) => false,
            Self::Unlock(password) => !password.is_empty(),
            Self::Create(_) | Self::Restore(_) | Self::Install(_) | Self::Unlocked(_) => true,
        }
    }

    pub fn focus_password(&mut self) {
        match self {
            Self::Unlock(password) => password.focus = true,
            Self::Create(form) => form.password.focus = true,
            Self::Restore(form) => form.password.focus = true,
            Self::Unlocked(browser) => match &mut browser.page {
                Page::Password(form) => form.current.focus = true,
                Page::Backup(form) => form.password.focus = true,
                Page::Entries | Page::Install(_) => {}
            },
            Self::Start | Self::Found(_) | Self::Install(_) => {}
        }
    }
}

pub enum Action {
    Go(Screen),
    /// Back to the start or unlock screen.
    Home,
    Lock,
    UseOldVault,
    UseNewVault,
    NextTheme,
    ToggleLockOnMinimize,
    Suggest,
    ChooseBackup,
    ChooseFolder,
    Submit,
    /// The search text changed.
    Search,
    /// A row of the list was chosen: the name of the entry.
    Open(String),
    /// The copy button of a row in the list.
    CopyRow(String, Secret),
    /// Something was done in the window of one entry.
    Detail(DetailAction),
    /// "+ Add" was chosen.
    New,
    Form(FormAction),
    /// Something was done in the sidebar, on another page, or in its window.
    Page(PageAction),
}

/// Draws the whole window.
// Each argument is a separate piece of the window's state; a struct would only rename them.
#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut egui::Ui,
    colors: &Palette,
    screen: &mut Screen,
    theme: Theme,
    lock_on_minimize: bool,
    busy: bool,
    message: Option<&Message>,
    places: &Places,
) -> Option<Action> {
    if let Screen::Unlocked(browser) = screen {
        return browse::show(ui, colors, browser, theme, lock_on_minimize, busy, message);
    }
    let mut action = None;
    egui::CentralPanel::default().show(ui, |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            if ui
                .add_enabled_ui(!busy, |ui| theme_button(ui, colors, theme))
                .inner
            {
                action = Some(Action::NextTheme);
            }
        });
        egui::ScrollArea::vertical().show(ui, |ui| {
            let margin = ((ui.available_width() - COLUMN_WIDTH) / 2.0).max(0.0);
            ui.horizontal(|ui| {
                ui.add_space(margin);
                ui.vertical(|ui| {
                    ui.set_width(COLUMN_WIDTH.min(ui.available_width()));
                    ui.add_space(32.0);
                    ui.heading(RichText::new("Credential Manager").color(colors.accent));
                    ui.add_space(8.0);
                    let chosen = ui
                        .add_enabled_ui(!busy, |ui| body(ui, colors, screen, places))
                        .inner;
                    action = chosen.or(action.take());
                    if busy {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Working...");
                        });
                    }
                    if let Some(message) = message {
                        message_line(ui, colors, message);
                    }
                });
            });
        });
    });
    action
}

fn body(
    ui: &mut egui::Ui,
    colors: &Palette,
    screen: &mut Screen,
    places: &Places,
) -> Option<Action> {
    if matches!(
        screen,
        Screen::Start | Screen::Create(_) | Screen::Unlock(_)
    ) {
        ui.weak(format!("Vault: {}", install::display_path(&places.vault)));
        if let Some(unused) = &places.unused {
            ui.weak(format!(
                "Another vault at the old location is not used: {}",
                install::display_path(unused)
            ));
        }
    }
    match screen {
        Screen::Found(old) => found(ui, colors, old, &places.vault),
        Screen::Start => start(ui, colors),
        Screen::Unlock(password) => unlock(ui, colors, password),
        Screen::Create(form) => create(ui, colors, form),
        Screen::Restore(form) => restore(ui, colors, form),
        Screen::Install(form) => install_form(ui, colors, form),
        // Drawn by `browse`, which needs the whole window.
        Screen::Unlocked(_) => None,
    }
}

fn start(ui: &mut egui::Ui, colors: &Palette) -> Option<Action> {
    ui.label("No vault was found next to this program.");
    let mut action = None;
    if primary(ui, colors, "Create a new vault") {
        let form = CreateForm {
            password: SecretInput::focused(),
            ..CreateForm::default()
        };
        action = Some(Action::Go(Screen::Create(form)));
    }
    if ui.button("Restore from a backup").clicked() {
        action = Some(Action::Go(Screen::Restore(RestoreForm::default())));
    }
    if ui.button("Install to a drive").clicked() {
        action = Some(Action::Go(Screen::Install(InstallForm::default())));
    }
    action
}

fn found(ui: &mut egui::Ui, colors: &Palette, old: &Path, new: &Path) -> Option<Action> {
    ui.label("No vault was found at the new location, but one exists at the old location.");
    ui.label(format!("Old: {}", install::display_path(old)));
    ui.label(format!("New: {}", install::display_path(new)));
    ui.weak(
        "This is asked at every start. To stop it, close cm and move the old vault folder so \
         that vault.cmv is at the new path.",
    );
    let mut action = None;
    if primary(ui, colors, "Use the old vault") {
        action = Some(Action::UseOldVault);
    }
    if ui.button("Start a new vault at the new location").clicked() {
        action = Some(Action::UseNewVault);
    }
    action
}

fn unlock(ui: &mut egui::Ui, colors: &Palette, password: &mut SecretInput) -> Option<Action> {
    ui.label("Enter the master password to unlock the vault.");
    let entered = password.show(ui, "Master password");
    (primary(ui, colors, "Unlock") || entered).then_some(Action::Submit)
}

fn create(ui: &mut egui::Ui, colors: &Palette, form: &mut CreateForm) -> Option<Action> {
    ui.label(
        "Choose a master password of at least 12 characters; common words, sequences, and \
         repeats are refused. If you forget it, the vault cannot be recovered.",
    );
    let first = form.password.show(ui, "Master password");
    let second = form.repeat.show(ui, "Repeat the master password");
    let mut action = None;
    if ui.button("Suggest a passphrase").clicked() {
        action = Some(Action::Suggest);
    }
    if let Some(suggestion) = &form.suggestion {
        ui.label(RichText::new(suggestion.as_str()).monospace().strong());
        ui.weak("Shown in the clear. Write it on paper, then type it in both boxes.");
    }
    ui.horizontal(|ui| {
        if primary(ui, colors, "Create vault") || first || second {
            action = Some(Action::Submit);
        }
        if ui.button("Back").clicked() {
            action = Some(Action::Home);
        }
    });
    action
}

fn restore(ui: &mut egui::Ui, colors: &Palette, form: &mut RestoreForm) -> Option<Action> {
    ui.label(
        "Choose a backup made by cm (.cmb) and type the master password it had then. That \
         becomes the master password of the vault.",
    );
    let mut action = None;
    if ui.button("Choose backup file...").clicked() {
        action = Some(Action::ChooseBackup);
    }
    match &form.file {
        Some(file) => ui.label(file.display().to_string()),
        None => ui.weak("No file chosen."),
    };
    let entered = form.password.show(ui, "Master password of the backup");
    ui.horizontal(|ui| {
        if primary(ui, colors, "Restore vault") || entered {
            action = Some(Action::Submit);
        }
        if ui.button("Back").clicked() {
            action = Some(Action::Home);
        }
    });
    action
}

fn install_form(ui: &mut egui::Ui, colors: &Palette, form: &mut InstallForm) -> Option<Action> {
    ui.label(
        "Copy cm.exe and README.txt to a USB drive or folder. Files with those names there are \
         replaced; no vault is copied or touched.",
    );
    let label = ui.label("Drive letter (for example E:) or folder");
    ui.text_edit_singleline(&mut form.target)
        .labelled_by(label.id);
    let mut action = None;
    if ui.button("Choose folder...").clicked() {
        action = Some(Action::ChooseFolder);
    }
    ui.horizontal(|ui| {
        if primary(ui, colors, "Install") {
            action = Some(Action::Submit);
        }
        if ui.button("Back").clicked() {
            action = Some(Action::Home);
        }
    });
    action
}

pub fn theme_glyph(theme: Theme) -> Glyph {
    match theme {
        Theme::System => Glyph::Monitor,
        Theme::Light => Glyph::Sun,
        Theme::Dark => Glyph::Moon,
    }
}

/// The theme button of the closed-vault screens: the icon of the theme in use.
fn theme_button(ui: &mut egui::Ui, colors: &Palette, theme: Theme) -> bool {
    let label = format!("Theme: {theme:?}");
    icon_button(ui, colors, theme_glyph(theme), &label).clicked()
}

/// A button that is only a picture, without a frame. `label` is its tooltip and the name a
/// screen reader says.
pub fn icon_button(ui: &mut egui::Ui, colors: &Palette, glyph: Glyph, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    let color = if response.hovered() || response.has_focus() {
        colors.accent
    } else {
        colors.text
    };
    icons::glyph(ui, rect.shrink(6.0), glyph, color);
    response.on_hover_text(label)
}

/// The outcome of the last action, red when it failed.
pub fn message_line(ui: &mut egui::Ui, colors: &Palette, message: &Message) {
    let color = if message.is_error {
        colors.danger
    } else {
        colors.muted
    };
    ui.colored_label(color, &message.text);
}

/// The one highlighted button of a screen.
pub fn primary(ui: &mut egui::Ui, colors: &Palette, text: &str) -> bool {
    let text = RichText::new(text).color(colors.on_accent);
    ui.add(Button::new(text).fill(colors.accent)).clicked()
}

/// The one highlighted button of a question that destroys or replaces something.
pub fn danger(ui: &mut egui::Ui, colors: &Palette, text: &str) -> bool {
    let text = RichText::new(text).color(colors.on_accent);
    ui.add(Button::new(text).fill(colors.danger)).clicked()
}

/// The space between the edge of a floating window and what it shows.
const MODAL_PADDING: i8 = 20;

/// A floating window over what is already on screen.
pub fn modal(ctx: &egui::Context, id: &'static str) -> egui::Modal {
    let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(MODAL_PADDING);
    egui::Modal::new(egui::Id::unique(id)).frame(frame)
}

/// True in the first frame of something that was not drawn in the one before. Call it in every
/// frame in which the thing is drawn.
pub fn just_opened(ctx: &egui::Context, id: &'static str) -> bool {
    let now = ctx.cumulative_pass_nr();
    let id = egui::Id::unique((id, "last-drawn"));
    let last = ctx.data_mut(|data| {
        let last = data.get_temp::<u64>(id);
        data.insert_temp(id, now);
        last
    });
    last.is_none_or(|last| last + 1 < now)
}

/// A question on top of another window, which stays visible behind it.
pub struct Question<'a> {
    pub id: &'static str,
    pub text: &'a str,
    pub yes: &'a str,
    pub no: &'a str,
    /// "Yes" destroys something.
    pub dangerous: bool,
}

/// `Some(true)` for "yes", `Some(false)` for "no", Esc, or a click outside. "No" has the
/// keyboard focus at first.
pub fn ask(ctx: &egui::Context, colors: &Palette, question: &Question) -> Option<bool> {
    let first = just_opened(ctx, question.id);
    let shown = modal(ctx, question.id).show(ctx, |ui| {
        ui.set_width(320.0_f32.min(ctx.content_rect().width() - 64.0));
        ui.label(question.text);
        let mut answer = None;
        ui.horizontal(|ui| {
            let button = if question.dangerous { danger } else { primary };
            if button(ui, colors, question.yes) {
                answer = Some(true);
            }
            let no = ui.button(question.no);
            if first {
                no.request_focus();
            }
            if no.clicked() {
                answer = Some(false);
            }
        });
        answer
    });
    let closed = shown.should_close();
    shown.inner.or(closed.then_some(false))
}

/// What an installation did, for the message line.
pub fn installed(done: &Installed) -> String {
    let replaced = if done.replaced {
        " An older copy was replaced."
    } else {
        ""
    };
    let vault = if done.vault_found {
        "which was found and left untouched"
    } else {
        "which does not exist yet: open the program there to create one or restore a backup"
    };
    let old_copy = if done.old_copy {
        " A program in the bin folder of that drive was left alone."
    } else {
        ""
    };
    format!(
        "Installed and checked: {} ({} KB).{replaced} That copy uses the vault at {}, {vault}.{old_copy}",
        install::display_path(&done.program),
        done.kilobytes,
        install::display_path(&done.vault),
    )
}
