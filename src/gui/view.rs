// What the window shows and what each click does.

use super::browse::{Browser, Row};
use super::detail::{Detail, DetailAction, Shown};
use super::form::{EntryForm, FormAction};
use super::icons;
use super::idle::IdleLock;
use super::pages::{self, Dialog, Nav, Page, PageAction, Shortcut};
use super::screens::{self, Action, Screen};
use super::theme;
use super::worker::{Done, Worker};
use crate::app::{AppError, Secret, Session};
use crate::clock;
use crate::instance_lock::InstanceLock;
use crate::location::Location;
use crate::master_password;
use crate::settings::Theme;
use eframe::egui;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;
use zeroize::Zeroizing;

/// A backup is far smaller; this only stops a wrongly chosen huge file from being read.
const MAX_BACKUP_BYTES: u64 = 8 * 1024 * 1024;

/// Closing the window while something typed is not saved.
#[derive(Clone, Copy, PartialEq)]
enum Closing {
    No,
    Asking,
    /// Answered: the next close request goes through.
    Confirmed,
}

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
    lock_on_minimize: bool,
    places: screens::Places,
    /// Keeps other cm programs away from the vault in use.
    instance: Option<InstanceLock>,
    /// The add or edit form was open at the last look.
    had_form: bool,
    closing: Closing,
}

impl App {
    pub fn new(ctx: &egui::Context, session: Session) -> Self {
        let theme = session.theme();
        ctx.set_theme(preference(theme));
        // Windows then leaves the window out of screenshots, recordings, and screen sharing.
        ctx.send_viewport_cmd(egui::ViewportCommand::ContentProtected(true));
        Self {
            lock_on_minimize: session.lock_on_minimize(),
            had_form: false,
            closing: Closing::No,
            places: screens::Places::new(session.path(), None),
            instance: None,
            idle: IdleLock::new(session.idle(), Instant::now()),
            screen: Screen::home(session.vault_exists()),
            worker: Worker::new(session),
            theme,
            message: None,
        }
    }

    /// Where the program looks for its vault. With only an old vault, the window asks first.
    pub fn set_location(&mut self, location: Location, instance: Option<InstanceLock>) {
        if let Some(old) = location.only_old() {
            self.screen = Screen::Found(old.to_path_buf());
            self.places = screens::Places::new(&location.vault, None);
        } else {
            self.places = screens::Places::new(&location.vault, location.old.as_deref());
        }
        self.instance = instance;
    }

    /// The answer to that question. It is not remembered: the next start asks again.
    fn choose_vault(&mut self, ctx: &egui::Context, path: PathBuf) {
        let Some(session) = self.worker.session() else {
            return;
        };
        match InstanceLock::acquire(&path) {
            Ok(instance) => {
                self.instance = Some(instance);
                session.use_vault(path);
                // The settings belong to the vault.
                self.theme = session.theme();
                self.lock_on_minimize = session.lock_on_minimize();
                ctx.set_theme(preference(self.theme));
                self.screen = Screen::home(session.vault_exists());
                self.places = screens::Places::new(session.path(), None);
                self.message = None;
            }
            Err(e) => self.message = Some(Message::error(e)),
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
        self.guard_close(ctx);
        let minimized =
            self.lock_on_minimize && ctx.input(|input| input.viewport().minimized == Some(true));
        let Some(session) = self.worker.session() else {
            return;
        };
        session.tick(now);
        if minimized && self.screen.holds_something() {
            let what = discarded(&self.screen);
            session.lock_keeping_clipboard();
            self.screen = Screen::home(session.vault_exists());
            self.message = Some(info(format!("Minimized: {what}.")));
        }
        if self.idle.expired(now) {
            if self.screen.holds_something() {
                let what = discarded(&self.screen);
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
        self.forget_typed(ctx);
        // A lock may just have dropped what the question was about.
        if self.closing == Closing::Asking && !self.unsaved() {
            self.closing = Closing::No;
        }
        ctx.request_repaint_after(wake.saturating_duration_since(now));
    }

    /// Typed in a form and not yet stored anywhere.
    fn unsaved(&self) -> bool {
        match &self.screen {
            Screen::Unlocked(browser) => {
                browser.form.as_ref().is_some_and(|form| form.changed())
                    || matches!(&browser.page, Page::Password(form) if form.has_input())
            }
            Screen::Create(form) => !form.password.is_empty() || !form.repeat.is_empty(),
            _ => false,
        }
    }

    /// Holds the window open while a call is running, and asks before typed input is lost.
    fn guard_close(&mut self, ctx: &egui::Context) {
        if !ctx.input(|input| input.viewport().close_requested()) {
            return;
        }
        if self.worker.busy() {
            self.message = Some(info(
                "Still working: close the window again when this has finished.",
            ));
        } else if self.closing != Closing::Confirmed && self.unsaved() {
            self.closing = Closing::Asking;
        } else {
            return;
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        // It may have been closed from the taskbar while minimized.
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        ctx.request_repaint();
    }

    fn ask_close(&mut self, ctx: &egui::Context, colors: &theme::Palette) {
        if self.closing != Closing::Asking {
            return;
        }
        let question = screens::Question {
            id: "confirm-close",
            text: "Close without saving? What you typed will be lost.",
            yes: "Close without saving",
            no: "Keep editing",
            dangerous: false,
        };
        match screens::ask(ctx, colors, &question) {
            Some(true) => {
                self.closing = Closing::Confirmed;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Some(false) => self.closing = Closing::No,
            None => {}
        }
    }

    /// egui keeps the undo history of a text box, which holds copies of what was typed, also
    /// after the box is gone. When the form closes (saved, dropped, or locked), drop it all.
    /// Freed, not overwritten with zeros: egui offers no way to do that.
    fn forget_typed(&mut self, ctx: &egui::Context) {
        let has_form = matches!(&self.screen, Screen::Unlocked(browser) if browser.form.is_some());
        if self.had_form && !has_form {
            ctx.data_mut(|data| data.remove_by_type::<egui::text_edit::TextEditState>());
        }
        self.had_form = has_form;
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
            Done::PasswordChanged(result) => result.map(|old_copies| {
                if let Screen::Unlocked(browser) = &mut self.screen {
                    browser.page = Page::Entries;
                    browser.dialog =
                        (!old_copies.is_empty()).then_some(Dialog::OldCopies(old_copies));
                }
                Some(info(
                    "Master password changed; the .bak backup file was updated too.",
                ))
            }),
        };
        self.message = outcome.unwrap_or_else(|e: AppError| {
            // Ready for the next attempt.
            self.screen.focus_password();
            // A failed write locks the vault.
            if let (Screen::Unlocked(_), Some(session)) = (&self.screen, self.worker.session()) {
                if session.check_unlocked().is_err() {
                    self.screen = Screen::home(session.vault_exists());
                }
            }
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
            Action::UseOldVault => {
                if let Screen::Found(old) = &self.screen {
                    let old = old.clone();
                    self.choose_vault(ctx, old);
                }
            }
            Action::UseNewVault => self.choose_vault(ctx, self.places.vault.clone()),
            Action::NextTheme => self.next_theme(ctx),
            Action::ToggleLockOnMinimize => self.toggle_lock_on_minimize(),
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
            Action::CopyRow(name, which) => self.copy_row(&name, which),
            Action::Detail(action) => self.entry_action(action),
            Action::New => self.add_entry(),
            Action::Form(action) => self.form_action(action),
            Action::Page(action) => self.page_action(ctx, frame, action),
        }
    }

    /// The sidebar, the other pages, and their windows.
    fn page_action(
        &mut self,
        ctx: &egui::Context,
        frame: Option<&eframe::Frame>,
        action: PageAction,
    ) {
        // While the worker has the session nothing else can be asked for.
        if self.worker.busy() {
            return;
        }
        let Screen::Unlocked(browser) = &mut self.screen else {
            return;
        };
        match action {
            PageAction::Go(nav) => {
                browser.page = Page::open(nav);
                browser.dialog = None;
                self.message = None;
                if nav == Nav::Entries {
                    self.refresh();
                }
            }
            PageAction::Show(dialog) => {
                // A restore is only asked about when it has what it needs.
                if matches!(dialog, Dialog::Restore) {
                    let Page::Backup(form) = &browser.page else {
                        return;
                    };
                    if form.file.is_none() || form.password.is_empty() {
                        self.message = Some(Message::error(
                            "choose a backup file and type its master password first",
                        ));
                        return;
                    }
                }
                browser.dialog = Some(dialog);
            }
            PageAction::Dismiss => browser.dialog = None,
            PageAction::Suggest => {
                if let Page::Password(form) = &mut browser.page {
                    form.suggestion = Some(master_password::passphrase());
                }
            }
            PageAction::ChangePassword => self.change_password(ctx),
            PageAction::ChooseBackup => {
                if let Page::Backup(form) = &mut browser.page {
                    let dialog = with_parent(rfd::FileDialog::new(), frame);
                    if let Some(file) = dialog.add_filter("cm backup", &["cmb"]).pick_file() {
                        form.file = Some(file);
                    }
                }
            }
            PageAction::SaveBackup => {
                let today = clock::format_utc(clock::now_unix());
                let name = format!("cm-backup-{}.cmb", today.get(..10).unwrap_or_default());
                let dialog = with_parent(rfd::FileDialog::new(), frame)
                    .add_filter("cm backup", &["cmb"])
                    .set_file_name(name);
                if let Some(path) = dialog.save_file() {
                    self.save_backup(path);
                }
            }
            PageAction::ChooseFolder => {
                if let Page::Install(form) = &mut browser.page {
                    if let Some(folder) = with_parent(rfd::FileDialog::new(), frame).pick_folder() {
                        form.target = folder.display().to_string();
                    }
                }
            }
            PageAction::AskInstall => {
                if let Page::Install(form) = &browser.page {
                    let target = form.target.trim().to_owned();
                    self.message = None;
                    if target.is_empty() {
                        self.message = Some(Message::error("type a drive letter or a folder"));
                    } else {
                        browser.dialog = Some(Dialog::Install(target));
                    }
                }
            }
            PageAction::Install(target) => {
                browser.dialog = None;
                self.message = None;
                self.worker.start(ctx, move |session| {
                    Done::Installed(session.install(&target))
                });
            }
            PageAction::Restore => {
                browser.dialog = None;
                let Page::Backup(form) = &mut browser.page else {
                    return;
                };
                let Some(path) = form.file.clone() else {
                    return;
                };
                let password = form.password.take();
                self.message = None;
                self.worker.start(ctx, move |session| {
                    Done::Restored(
                        read_backup(&path).and_then(|file| session.restore(&file, &password)),
                    )
                });
            }
            PageAction::DeleteOldCopies => {
                browser.dialog = None;
                if let Some(session) = self.worker.session() {
                    self.message = Some(match session.delete_old_copies() {
                        Ok(count) => info(format!("Old copies deleted: {count}.")),
                        Err(e) => Message::error(e.message),
                    });
                }
            }
        }
    }

    fn change_password(&mut self, ctx: &egui::Context) {
        let Screen::Unlocked(browser) = &mut self.screen else {
            return;
        };
        let Page::Password(form) = &mut browser.page else {
            return;
        };
        if form.current.is_empty() || form.new.is_empty() {
            self.message = Some(Message::error("type the current and the new password"));
            return;
        }
        if form.new.as_str() != form.repeat.as_str() {
            form.repeat.clear();
            form.repeat.focus = true;
            self.message = Some(Message::error("the two new passwords are not the same"));
            return;
        }
        let current = form.current.take();
        // Kept until it is accepted, so a refused one can be corrected.
        let new = Zeroizing::new(form.new.as_str().to_owned());
        self.message = None;
        self.worker.start(ctx, move |session| {
            Done::PasswordChanged(session.change_password(&current, &new))
        });
    }

    fn save_backup(&mut self, path: PathBuf) {
        let Some(session) = self.worker.session() else {
            return;
        };
        let saved = session.backup().and_then(|(bytes, entries)| {
            write_backup(path, &bytes)?;
            Ok(entries)
        });
        self.message = Some(match saved {
            Ok(entries) => info(format!(
                "Backup saved ({entries} {}).",
                if entries == 1 { "entry" } else { "entries" }
            )),
            Err(e) => Message::error(e.message),
        });
    }

    fn shortcut(&mut self, ctx: &egui::Context) {
        let Screen::Unlocked(browser) = &mut self.screen else {
            return;
        };
        // The form and the windows of the pages handle their own keys.
        if self.worker.busy()
            || self.closing == Closing::Asking
            || browser.form.is_some()
            || browser.dialog.is_some()
        {
            return;
        }
        let detail = browser.detail.is_some();
        let on_page = !matches!(browser.page, Page::Entries);
        let Some(shortcut) = pages::shortcut(ctx) else {
            return;
        };
        match shortcut {
            // The entry's window closes itself on Esc and only takes `c`.
            Shortcut::Copy => {
                if let Some(which) = browser.detail.as_ref().and_then(|d| d.first_secret()) {
                    self.entry_action(DetailAction::Copy(which));
                }
            }
            _ if detail => {}
            Shortcut::Leave => {
                if on_page {
                    self.page_action(ctx, None, PageAction::Go(Nav::Entries));
                }
            }
            Shortcut::Search => {
                if on_page {
                    self.page_action(ctx, None, PageAction::Go(Nav::Entries));
                }
                if let Screen::Unlocked(browser) = &mut self.screen {
                    browser.focus_search = true;
                }
            }
            Shortcut::Add | Shortcut::Generate => {
                browser.page = Page::Entries;
                browser.form = Some(Box::new(if shortcut == Shortcut::Add {
                    EntryForm::add()
                } else {
                    EntryForm::add_with_generator()
                }));
                self.message = None;
                self.refresh();
            }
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

    /// Copies from the list, with the same clearing as from the entry's window.
    fn copy_row(&mut self, name: &str, which: Secret) {
        let Some(session) = self.worker.session() else {
            return;
        };
        self.message = Some(match session.copy_secret(name, which) {
            Ok(()) => copied(session),
            Err(e) => Message::error(e.message),
        });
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
            DetailAction::Copy(which) => session
                .copy_secret(&detail.name, which)
                .map(|()| Some(copied(session))),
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

    fn toggle_lock_on_minimize(&mut self) {
        let Some(session) = self.worker.session() else {
            return;
        };
        self.lock_on_minimize = !self.lock_on_minimize;
        // As with the theme: if it cannot be saved, the choice lasts until closing.
        if let Err(e) = session.set_lock_on_minimize(self.lock_on_minimize) {
            self.message = Some(Message::error(e.message));
        }
    }

    fn draw(&mut self, ui: &mut egui::Ui, frame: Option<&eframe::Frame>) {
        // Only real input counts. It is read here and not in `tick`, because while the window
        // is hidden egui keeps reporting the input of the last frame it drew.
        if ui.input(|input| input.events.iter().any(is_user_input)) {
            self.idle.note_input(Instant::now());
        }
        self.shortcut(ui.ctx());
        let colors = theme::palette(ui.visuals().dark_mode);
        let action = screens::show(
            ui,
            colors,
            &mut self.screen,
            self.theme,
            self.lock_on_minimize,
            self.worker.busy(),
            self.message.as_ref(),
            &self.places,
        );
        if let Some(action) = action {
            self.apply(ui.ctx(), frame, action);
            ui.ctx().request_repaint();
        }
        self.ask_close(ui.ctx(), colors);
        self.forget_typed(ui.ctx());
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

/// What an automatic lock did, for the message line.
fn discarded(screen: &Screen) -> &'static str {
    match screen {
        Screen::Unlocked(_) => "locked",
        _ => "what was typed was discarded",
    }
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
    let failed = |e: std::io::Error| AppError::new(format!("the backup file cannot be read: {e}"));
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(failed)?
        .take(MAX_BACKUP_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(failed)?;
    if bytes.len() as u64 > MAX_BACKUP_BYTES {
        return Err(AppError::new("that file is too large to be a backup"));
    }
    Ok(bytes)
}

/// Writes a backup beside its final name first, so a failure leaves no half file. The name
/// always ends in `.cmb`, so the vault itself can never be overwritten from the Save window.
fn write_backup(mut path: PathBuf, bytes: &[u8]) -> Result<(), AppError> {
    let failed = |e: std::io::Error| AppError::new(format!("the backup was not saved: {e}"));
    let is_backup = |p: &Path| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("cmb"));
    if !is_backup(&path) {
        path.as_mut_os_string().push(".cmb");
        // The Save window asked about the name as typed, not about this one.
        if path.exists() {
            return Err(AppError::new(format!(
                "{} already exists; choose it in the list to replace it",
                path.display()
            )));
        }
    }
    let mut partial = path.clone();
    partial.as_mut_os_string().push(".tmp");
    let written = File::create(&partial)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()))
        .and_then(|()| std::fs::rename(&partial, &path));
    if written.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    written.map_err(failed)
}

/// What the message line says after a secret was copied.
fn copied(session: &Session) -> Message {
    info(format!(
        "Copied; cleared automatically in {} seconds if you have not replaced it.",
        session.clear_after().as_secs()
    ))
}

fn info(text: impl Into<String>) -> Message {
    Message {
        text: text.into(),
        is_error: false,
    }
}

#[cfg(test)]
mod tests;
