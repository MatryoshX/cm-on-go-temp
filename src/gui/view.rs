// What the window shows and what each click does.

use super::browse::{Browser, Row};
use super::detail::{Detail, DetailAction, Shown};
use super::form::{EntryForm, FormAction};
use super::icons;
use super::idle::IdleLock;
use super::screens::{self, Action, Screen};
use super::theme;
use super::worker::{Done, Worker};
use crate::app::{AppError, Session};
use crate::master_password;
use crate::settings::Theme;
use eframe::egui;
use std::fs::File;
use std::io::Read;
use std::time::Instant;
use zeroize::Zeroizing;

/// A backup is far smaller; this only stops a wrongly chosen huge file from being read.
const MAX_BACKUP_BYTES: u64 = 8 * 1024 * 1024;

/// A line under the screen: the outcome of the last action.
pub struct Message {
    pub text: String,
    pub is_error: bool,
}

impl Message {
    pub fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_error: true,
        }
    }
}

pub struct App {
    worker: Worker,
    screen: Screen,
    theme: Theme,
    message: Option<Message>,
    idle: IdleLock,
}

impl App {
    pub fn new(ctx: &egui::Context, session: Session) -> Self {
        let theme = session.theme();
        ctx.set_theme(preference(theme));
        Self {
            idle: IdleLock::new(session.idle(), Instant::now()),
            screen: Screen::home(session.vault_exists()),
            worker: Worker::new(session),
            theme,
            message: None,
        }
    }

    /// Work that does not depend on the window being visible: results of the worker, the
    /// automatic lock, hiding what was shown, and clearing the clipboard.
    fn tick(&mut self, ctx: &egui::Context, now: Instant) {
        if let Some(done) = self.worker.poll() {
            // The time spent waiting does not count as being away.
            self.idle.note_input(now);
            self.finish(done);
        }
        let Some(session) = self.worker.session() else {
            return;
        };
        session.tick(now);
        if self.idle.expired(now) {
            if self.screen.holds_something() {
                let what = match self.screen {
                    Screen::Unlocked(_) => "locked",
                    _ => "what was typed was discarded",
                };
                session.lock();
                self.screen = Screen::home(session.vault_exists());
                self.message = Some(info(format!("No activity: {what}.")));
            }
            self.idle.note_input(now);
        }
        let hide = match &mut self.screen {
            Screen::Unlocked(browser) => browser.detail.as_mut().and_then(|d| d.expire(now)),
            _ => None,
        };
        let wake = [session.clipboard_due(), hide]
            .into_iter()
            .flatten()
            .fold(self.idle.due(), Instant::min);
        for notice in session.take_notices() {
            self.message = Some(Message::error(notice));
        }
        ctx.request_repaint_after(wake.saturating_duration_since(now));
    }

    fn finish(&mut self, done: Done) {
        let outcome = match done {
            Done::Opened(result) => result.map(|_| {
                self.show_vault();
                None
            }),
            Done::Restored(result) => result.map(|restored| {
                self.show_vault();
                let kept = restored.kept.map_or_else(String::new, |path| {
                    format!(" The vault it replaced is kept as {}.", path.display())
                });
                Some(info(format!("Vault restored from the backup.{kept}")))
            }),
            Done::Installed(result) => result.map(|done| Some(info(screens::installed(&done)))),
        };
        self.message = outcome.unwrap_or_else(|e: AppError| {
            // Ready for the next attempt.
            self.screen.focus_password();
            Some(Message::error(e.message))
        });
    }

    fn apply(&mut self, ctx: &egui::Context, frame: Option<&eframe::Frame>, action: Action) {
        match action {
            Action::Go(screen) => {
                self.screen = screen;
                self.message = None;
            }
            Action::Home => {
                if let Some(session) = self.worker.session() {
                    self.screen = Screen::home(session.vault_exists());
                    self.message = None;
                }
            }
            Action::Lock => {
                if let Some(session) = self.worker.session() {
                    session.lock();
                    self.screen = Screen::home(session.vault_exists());
                    self.message = None;
                }
            }
            Action::NextTheme => self.next_theme(ctx),
            Action::Suggest => {
                if let Screen::Create(form) = &mut self.screen {
                    form.suggestion = Some(master_password::passphrase());
                }
            }
            Action::ChooseBackup => {
                if let Screen::Restore(form) = &mut self.screen {
                    let dialog = with_parent(rfd::FileDialog::new(), frame);
                    if let Some(file) = dialog.add_filter("cm backup", &["cmb"]).pick_file() {
                        form.file = Some(file);
                    }
                }
            }
            Action::ChooseFolder => {
                if let Screen::Install(form) = &mut self.screen {
                    if let Some(folder) = with_parent(rfd::FileDialog::new(), frame).pick_folder() {
                        form.target = folder.display().to_string();
                    }
                }
            }
            Action::Submit => self.submit(ctx),
            Action::Search => self.refresh(),
            Action::Open(name) => self.open_entry(&name),
            Action::Detail(action) => self.entry_action(action),
            Action::New => self.add_entry(),
            Action::Form(action) => self.form_action(action),
        }
    }

    fn show_vault(&mut self) {
        self.screen = Screen::Unlocked(Browser::default());
        self.refresh();
    }

    /// Reads the rows of the list again, for the current search text.
    fn refresh(&mut self) {
        let (Some(session), Screen::Unlocked(browser)) = (self.worker.session(), &mut self.screen)
        else {
            return;
        };
        match session.entries(&browser.query) {
            Ok(found) => browser.rows = found.into_iter().map(Row::from).collect(),
            Err(e) => self.message = Some(Message::error(e.message)),
        }
    }

    fn open_entry(&mut self, name: &str) {
        let (Some(session), Screen::Unlocked(browser)) = (self.worker.session(), &mut self.screen)
        else {
            return;
        };
        self.message = None;
        match session.entry(name) {
            Ok(entry) => {
                let icon = icons::resolve(&entry.icon, &entry.service, &entry.url);
                browser.detail = Some(Box::new(Detail::new(entry, icon)));
            }
            Err(e) => self.message = Some(Message::error(e.message)),
        }
    }

    fn add_entry(&mut self) {
        if let Screen::Unlocked(browser) = &mut self.screen {
            browser.form = Some(Box::new(EntryForm::add()));
            self.message = None;
        }
    }

    /// Saves or closes the add or edit form. A refused entry keeps the form as typed.
    fn form_action(&mut self, action: FormAction) {
        let (Some(session), Screen::Unlocked(browser)) = (self.worker.session(), &mut self.screen)
        else {
            return;
        };
        let Some(form) = &browser.form else {
            return;
        };
        self.message = None;
        // Saving an unchanged entry writes nothing and keeps its "Updated" time.
        let unchanged = form.editing.is_some() && !form.changed();
        if matches!(action, FormAction::Close) || unchanged {
            browser.form = None;
            return;
        }
        let saved = match &form.editing {
            Some(name) => session.edit(name, form.edits()),
            None => session.add(form.new_entry()),
        };
        let edited = form.editing.is_some();
        match saved {
            Ok(name) => {
                browser.form = None;
                browser.detail = None;
                self.refresh();
                if edited {
                    self.open_entry(&name);
                }
                let done = if edited {
                    "Entry saved."
                } else {
                    "Entry added."
                };
                self.message = Some(info(done));
            }
            Err(e) => {
                self.message = Some(Message::error(e.message));
                // A failed write locks the vault.
                if session.check_unlocked().is_err() {
                    self.screen = Screen::home(session.vault_exists());
                }
            }
        }
    }

    /// What was asked for in the window of one entry.
    fn entry_action(&mut self, action: DetailAction) {
        let (Some(session), Screen::Unlocked(browser)) = (self.worker.session(), &mut self.screen)
        else {
            return;
        };
        let Some(detail) = &mut browser.detail else {
            return;
        };
        self.message = None;
        if matches!(action, DetailAction::Edit) {
            detail.hide();
            match session.entry(&detail.name) {
                Ok(entry) => browser.form = Some(Box::new(EntryForm::edit(entry))),
                Err(e) => self.message = Some(Message::error(e.message)),
            }
            return;
        }
        let now = Instant::now();
        let deleting = matches!(action, DetailAction::Delete);
        let outcome = match action {
            // Handled above: it opens the form and changes nothing by itself.
            DetailAction::Edit => Ok(None),
            DetailAction::Close => {
                browser.detail = None;
                Ok(None)
            }
            DetailAction::Reveal(which) if detail.is_revealed(which) => {
                detail.hide();
                Ok(None)
            }
            DetailAction::Reveal(which) => session.secret(&detail.name, which).map(|value| {
                let value = Zeroizing::new(value.to_owned());
                detail.show_secret(Shown::Value(which, value), now);
                None
            }),
            DetailAction::Copy(which) => session.copy_secret(&detail.name, which).map(|()| {
                Some(info(format!(
                    "Copied; cleared automatically in {} seconds if you have not replaced it.",
                    session.clear_after().as_secs()
                )))
            }),
            DetailAction::Qr => session.password_qr(&detail.name).map(|(width, cells)| {
                detail.show_secret(Shown::Qr(width, Zeroizing::new(cells)), now);
                None
            }),
            DetailAction::Delete => session.delete(&detail.name).map(|()| {
                browser.detail = None;
                Some(info("Entry deleted."))
            }),
        };
        match outcome {
            Ok(message) => self.message = message,
            Err(e) => {
                self.message = Some(Message::error(e.message));
                // A failed write locks the vault.
                if session.check_unlocked().is_err() {
                    self.screen = Screen::home(session.vault_exists());
                }
            }
        }
        if deleting {
            self.refresh();
        }
    }

    /// Sends the form of the current screen to the worker.
    fn submit(&mut self, ctx: &egui::Context) {
        if self.worker.busy() {
            return;
        }
        self.message = None;
        match &mut self.screen {
            Screen::Unlock(password) if !password.is_empty() => {
                let password = password.take();
                self.worker
                    .start(ctx, move |session| Done::Opened(session.unlock(&password)));
            }
            Screen::Create(form) if !form.password.is_empty() => {
                if form.password.as_str() != form.repeat.as_str() {
                    form.repeat.clear();
                    form.repeat.focus = true;
                    self.message = Some(Message::error("the two passwords are not the same"));
                    return;
                }
                // Kept until the vault exists, so a refused password can be corrected.
                let password = Zeroizing::new(form.password.as_str().to_owned());
                self.worker
                    .start(ctx, move |session| Done::Opened(session.create(&password)));
            }
            Screen::Restore(form) if !form.password.is_empty() => {
                let Some(path) = form.file.clone() else {
                    self.message = Some(Message::error("choose a backup file first"));
                    return;
                };
                let password = form.password.take();
                self.worker.start(ctx, move |session| {
                    Done::Restored(
                        read_backup(&path).and_then(|file| session.restore(&file, &password)),
                    )
                });
            }
            Screen::Install(form) => {
                let target = form.target.clone();
                self.worker.start(ctx, move |session| {
                    Done::Installed(session.install(&target))
                });
            }
            _ => {}
        }
    }

    fn next_theme(&mut self, ctx: &egui::Context) {
        let Some(session) = self.worker.session() else {
            return;
        };
        self.theme = match self.theme {
            Theme::System => Theme::Light,
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::System,
        };
        ctx.set_theme(preference(self.theme));
        // A read-only drive must not get in the way; the choice then lasts until closing.
        if let Err(e) = session.set_theme(self.theme) {
            self.message = Some(Message::error(e.message));
        }
    }

    fn draw(&mut self, ui: &mut egui::Ui, frame: Option<&eframe::Frame>) {
        // Only real input counts. It is read here and not in `tick`, because while the window
        // is hidden egui keeps reporting the input of the last frame it drew.
        if ui.input(|input| input.events.iter().any(is_user_input)) {
            self.idle.note_input(Instant::now());
        }
        let colors = theme::palette(ui.visuals().dark_mode);
        let action = screens::show(
            ui,
            colors,
            &mut self.screen,
            self.theme,
            self.worker.busy(),
            self.message.as_ref(),
        );
        if let Some(action) = action {
            self.apply(ui.ctx(), frame, action);
            ui.ctx().request_repaint();
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick(ctx, Instant::now());
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.draw(ui, Some(frame));
    }

    /// Closing the window locks: the clipboard is cleared if it still holds our copy. A call
    /// that is still running keeps the session; it is dropped with the program.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(session) = self.worker.session() {
            session.lock();
        }
    }
}

fn is_user_input(event: &egui::Event) -> bool {
    use egui::Event;
    matches!(
        event,
        Event::Key { .. }
            | Event::Text(_)
            | Event::Paste(_)
            | Event::Ime(_)
            | Event::PointerMoved(_)
            | Event::PointerButton { .. }
            | Event::MouseWheel { .. }
            | Event::Touch { .. }
            | Event::AccessKitActionRequest(_)
    )
}

fn preference(theme: Theme) -> egui::ThemePreference {
    match theme {
        Theme::System => egui::ThemePreference::System,
        Theme::Light => egui::ThemePreference::Light,
        Theme::Dark => egui::ThemePreference::Dark,
    }
}

/// Makes a file dialog belong to the window, so that it cannot get lost behind it.
fn with_parent(dialog: rfd::FileDialog, frame: Option<&eframe::Frame>) -> rfd::FileDialog {
    match frame {
        Some(frame) => dialog.set_parent(frame),
        None => dialog,
    }
}

fn read_backup(path: &std::path::Path) -> Result<Vec<u8>, AppError> {
    let failed =
        |e: std::io::Error| AppError::failed(format!("the backup file cannot be read: {e}"));
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(failed)?
        .take(MAX_BACKUP_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(failed)?;
    if bytes.len() as u64 > MAX_BACKUP_BYTES {
        return Err(AppError::invalid("that file is too large to be a backup"));
    }
    Ok(bytes)
}

fn info(text: impl Into<String>) -> Message {
    Message {
        text: text.into(),
        is_error: false,
    }
}

#[cfg(test)]
mod tests;
