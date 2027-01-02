// The window is driven without a display: egui runs the frames, and the tests set what was
// typed and which button was used.

use super::*;
use crate::app::{NewEntry, Secret};
use crate::clipboard::test_support::Fake;
use crate::clipboard::Clipboard;
use crate::gui::browse::Browser;
use crate::gui::secret::SecretInput;
use crate::location::Location;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

const PASSWORD: &str = "orbit-lantern-cactus-91";
const IDLE: Duration = Duration::from_secs(300);

struct Window {
    app: App,
    ctx: egui::Context,
    dir: PathBuf,
    clipboard: Fake,
}

impl Window {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("cm-gui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let fake = Fake::default();
        let clipboard = Clipboard::with_board(Box::new(fake.clone()), Duration::from_secs(20));
        let mut session = Session::new(dir.join("vault.cmv"), clipboard, IDLE);
        session.unlock_target = Duration::from_millis(1);
        let ctx = egui::Context::default();
        theme::install(&ctx);
        Self {
            app: App::new(&ctx, session),
            ctx,
            dir,
            clipboard: fake,
        }
    }

    fn apply(&mut self, action: Action) {
        self.app.apply(&self.ctx, None, action);
    }

    fn frame(&mut self) {
        self.input(Vec::new());
    }

    fn input(&mut self, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(880.0, 640.0),
            )),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut output = self.ctx.run_ui(input, |ui| app.draw(ui, None));
        // Nothing is painted, so the textures are dropped on purpose.
        output.textures_delta.clear();
    }

    /// Runs the window's own loop until the worker is done.
    fn wait(&mut self) {
        while self.app.worker.busy() {
            thread::sleep(Duration::from_millis(5));
            self.app.tick(&self.ctx, Instant::now());
        }
    }

    fn type_new_password(&mut self, first: &str, second: &str) {
        let mut form = screens::CreateForm::default();
        type_into(&mut form.password, first);
        type_into(&mut form.repeat, second);
        self.apply(Action::Go(Screen::Create(form)));
        self.apply(Action::Submit);
        self.wait();
    }

    fn unlock_with(&mut self, password: &str) {
        let mut field = SecretInput::default();
        type_into(&mut field, password);
        self.apply(Action::Go(Screen::Unlock(field)));
        self.apply(Action::Submit);
        self.wait();
    }

    /// A new vault holding one entry, with that entry's window open.
    fn with_open_entry(name: &str) -> Self {
        let mut window = Self::new(name);
        window.type_new_password(PASSWORD, PASSWORD);
        let new = NewEntry {
            name: "bank".to_owned(),
            password: Zeroizing::new("s3cret-value".to_owned()),
            ..NewEntry::default()
        };
        window.app.worker.session().unwrap().add(new).unwrap();
        window.apply(Action::Search);
        window.apply(Action::Open("bank".to_owned()));
        window.frame();
        window
    }

    fn detail(&self) -> Option<&Detail> {
        match &self.app.screen {
            Screen::Unlocked(browser) => browser.detail.as_deref(),
            _ => None,
        }
    }

    fn form(&mut self) -> Option<&mut EntryForm> {
        match &mut self.app.screen {
            Screen::Unlocked(browser) => browser.form.as_deref_mut(),
            _ => None,
        }
    }

    /// Fills in the open form.
    fn fill(&mut self, name: &str, kind: Secret, value: &str) {
        let form = self.form().expect("the form is open");
        form.fields.name = name.to_owned();
        type_into(form.secret_mut(kind), value);
    }

    fn save(&mut self) {
        self.apply(Action::Form(FormAction::Save));
        self.frame();
    }

    fn stored(&mut self, name: &str, which: Secret) -> String {
        let session = self.app.worker.session().unwrap();
        session.secret(name, which).unwrap().to_owned()
    }

    fn entry_action(&mut self, action: DetailAction) {
        self.apply(Action::Detail(action));
        self.frame();
    }

    fn copied(&self) -> Option<String> {
        self.clipboard.0.lock().unwrap().clone()
    }

    fn error(&self) -> Option<&str> {
        let message = self.app.message.as_ref()?;
        message.is_error.then_some(message.text.as_str())
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Types into a field the way a user does: through egui, with a text event.
fn type_into(field: &mut SecretInput, text: &str) {
    let ctx = egui::Context::default();
    field.focus = true;
    for events in [vec![], vec![egui::Event::Text(text.to_owned())]] {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            field.show(ui, "Password");
        });
        output.textures_delta.clear();
    }
    assert_eq!(field.as_str(), text);
}

#[test]
fn starts_without_a_vault_and_creates_one() {
    let mut window = Window::new("create");
    assert!(matches!(window.app.screen, Screen::Start));
    window.type_new_password(PASSWORD, PASSWORD);
    assert!(matches!(window.app.screen, Screen::Unlocked(_)));
    window.apply(Action::Lock);
    assert!(matches!(window.app.screen, Screen::Unlock(_)));
}

#[test]
fn refuses_passwords_that_differ_or_are_weak() {
    let mut window = Window::new("refuse");
    window.type_new_password(PASSWORD, "something-else-entirely-7");
    assert_eq!(window.error(), Some("the two passwords are not the same"));
    window.type_new_password("password1234", "password1234");
    assert!(window.error().unwrap().starts_with("master password "));
    assert!(matches!(window.app.screen, Screen::Create(_)));
    assert!(!window.dir.join("vault.cmv").exists());
}

#[test]
fn unlocks_only_with_the_right_password() {
    let mut window = Window::new("unlock");
    window.type_new_password(PASSWORD, PASSWORD);
    window.apply(Action::Lock);
    window.unlock_with("not-the-password-at-all");
    assert!(window.error().is_some());
    assert!(matches!(window.app.screen, Screen::Unlock(_)));
    window.unlock_with(PASSWORD);
    assert!(matches!(window.app.screen, Screen::Unlocked(_)));
}

#[test]
fn locks_by_itself_after_the_idle_time() {
    let mut window = Window::new("idle");
    window.type_new_password(PASSWORD, PASSWORD);
    let now = Instant::now();
    window
        .app
        .tick(&window.ctx, now + IDLE - Duration::from_secs(1));
    assert!(matches!(window.app.screen, Screen::Unlocked(_)));
    // A frame without input, as drawn after a timer, is not activity.
    window.frame();
    window.app.tick(&window.ctx, now + IDLE);
    assert!(matches!(window.app.screen, Screen::Unlock(_)));
    assert!(window
        .app
        .worker
        .session()
        .unwrap()
        .check_unlocked()
        .is_err());
}

// Copying itself is tested in `install`; on Windows the TEMP folder is on the system drive,
// which is refused. An empty target shows that the request got past the lock check.
#[test]
fn install_is_offered_before_a_vault_exists() {
    let mut window = Window::new("install");
    window.apply(Action::Go(Screen::Install(Default::default())));
    window.apply(Action::Submit);
    window.wait();
    assert_eq!(
        window.error(),
        Some("enter a drive letter (for example E:) or a folder")
    );
}

#[test]
fn restores_a_backup_onto_a_drive_without_a_vault() {
    let mut source = Window::new("backup-source");
    source.type_new_password(PASSWORD, PASSWORD);
    let (bytes, _) = source.app.worker.session().unwrap().backup().unwrap();

    let mut window = Window::new("restore");
    let file = window.dir.join("backup.cmb");
    std::fs::write(&file, bytes).unwrap();
    let mut form = screens::RestoreForm {
        file: Some(file),
        ..Default::default()
    };
    type_into(&mut form.password, PASSWORD);
    window.apply(Action::Go(Screen::Restore(form)));
    window.apply(Action::Submit);
    window.wait();
    assert_eq!(window.error(), None);
    assert!(matches!(window.app.screen, Screen::Unlocked(_)));
    assert!(window.dir.join("vault.cmv").is_file());
}

#[test]
fn every_screen_draws_and_the_theme_is_remembered() {
    let mut window = Window::new("draw");
    for screen in [
        Screen::Start,
        Screen::Create(Default::default()),
        Screen::Restore(Default::default()),
        Screen::Install(Default::default()),
        Screen::Unlock(Default::default()),
        Screen::Unlocked(Default::default()),
    ] {
        window.apply(Action::Go(screen));
        window.frame();
    }
    window.apply(Action::NextTheme);
    assert_eq!(window.app.worker.session().unwrap().theme(), Theme::Light);
}

#[test]
fn lists_entries_and_searches_username_and_email() {
    let mut window = Window::new("list");
    window.type_new_password(PASSWORD, PASSWORD);
    for (name, username, email) in [("Alpha", "walker", ""), ("Beta", "", "post@example.org")] {
        let new = NewEntry {
            name: name.to_owned(),
            username: username.to_owned(),
            email: email.to_owned(),
            password: Zeroizing::new("x".to_owned()),
            ..NewEntry::default()
        };
        window.app.worker.session().unwrap().add(new).unwrap();
    }
    for (query, expected) in [
        ("", &["Alpha", "Beta"][..]),
        ("walk", &["Alpha"]),
        ("example.org", &["Beta"]),
        ("nothing", &[]),
    ] {
        let Screen::Unlocked(browser) = &mut window.app.screen else {
            panic!("the vault is open");
        };
        browser.query = query.to_owned();
        window.apply(Action::Search);
        window.frame();
        let Screen::Unlocked(browser) = &window.app.screen else {
            panic!("the vault is open");
        };
        let names: Vec<&str> = browser.rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, expected, "query {query:?}");
    }
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn click(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn escape_closes_the_entry_window() {
    let mut window = Window::with_open_entry("escape");
    assert!(window.detail().is_some());
    window.input(vec![key(egui::Key::Escape)]);
    assert!(window.detail().is_none());
}

#[test]
fn a_click_outside_closes_the_entry_window() {
    let mut window = Window::with_open_entry("outside");
    window.frame();
    let corner = egui::pos2(4.0, 4.0);
    window.input(vec![egui::Event::PointerMoved(corner)]);
    window.input(vec![click(corner, true)]);
    window.input(vec![click(corner, false)]);
    assert!(window.detail().is_none());
}

#[test]
fn a_shown_password_is_hidden_again() {
    let mut window = Window::with_open_entry("reveal");
    let shown = |window: &Window| window.detail().unwrap().is_revealed(Secret::Password);
    window.entry_action(DetailAction::Reveal(Secret::Password));
    assert!(shown(&window));
    window.entry_action(DetailAction::Reveal(Secret::Password));
    assert!(!shown(&window), "the same button hides it");

    window.entry_action(DetailAction::Reveal(Secret::Password));
    window
        .app
        .tick(&window.ctx, Instant::now() + Duration::from_secs(16));
    assert!(!shown(&window), "it hides by itself");

    window.entry_action(DetailAction::Reveal(Secret::Password));
    window.entry_action(DetailAction::Close);
    window.apply(Action::Open("bank".to_owned()));
    assert!(!shown(&window), "a reopened window starts hidden");
}

#[test]
fn a_copied_password_is_cleared() {
    let mut window = Window::with_open_entry("copy");
    window.entry_action(DetailAction::Copy(Secret::Password));
    assert_eq!(window.copied().as_deref(), Some("s3cret-value"));
    window.entry_action(DetailAction::Close);
    window
        .app
        .tick(&window.ctx, Instant::now() + Duration::from_secs(21));
    assert_eq!(window.copied(), None);

    window.apply(Action::Open("bank".to_owned()));
    window.entry_action(DetailAction::Copy(Secret::Password));
    window.apply(Action::Lock);
    assert_eq!(window.copied(), None);
}

#[test]
fn an_entry_is_deleted_from_its_window() {
    let mut window = Window::with_open_entry("delete");
    window.entry_action(DetailAction::Qr);
    assert_eq!(window.error(), None);
    window.entry_action(DetailAction::Delete);
    assert!(window.detail().is_none());
    let Screen::Unlocked(browser) = &window.app.screen else {
        panic!("the vault is open");
    };
    assert!(browser.rows.is_empty());
    assert!(window.app.worker.session().unwrap().entry("bank").is_err());
}

#[test]
fn adds_an_entry_with_the_form() {
    let mut window = Window::new("form-add");
    window.type_new_password(PASSWORD, PASSWORD);
    window.apply(Action::New);
    window.frame();
    window.fill("Mail", Secret::Key, "ab12-cd34 ef56");
    window.save();
    assert_eq!(window.error(), None);
    assert!(window.form().is_none());
    assert_eq!(window.stored("Mail", Secret::Key), "ab12cd34ef56");
}

#[test]
fn a_refused_entry_keeps_the_form_as_typed() {
    let mut window = Window::with_open_entry("form-refused");
    window.apply(Action::New);
    window.fill("BANK", Secret::Password, "another-value");
    window.save();
    assert!(window.error().is_some());
    let form = window.form().expect("still open");
    assert_eq!(form.secret_mut(Secret::Password).as_str(), "another-value");
}

#[test]
fn editing_keeps_the_secrets_that_were_left_empty() {
    let mut window = Window::with_open_entry("form-edit");
    window.entry_action(DetailAction::Edit);
    window.fill("Savings", Secret::Pin, "4321");
    window.save();
    assert_eq!(window.error(), None);
    assert_eq!(window.detail().unwrap().name, "Savings");
    assert_eq!(window.stored("Savings", Secret::Password), "s3cret-value");
    assert_eq!(window.stored("Savings", Secret::Pin), "4321");
}

#[test]
fn escape_asks_before_discarding_what_was_typed() {
    let mut window = Window::with_open_entry("form-discard");
    window.entry_action(DetailAction::Edit);
    window.frame();
    // The name field has the focus, as it does for a user.
    window.input(vec![egui::Event::Text("x".to_owned())]);
    window.input(vec![key(egui::Key::Escape)]);
    window.frame();
    assert!(window.form().is_some(), "asks first");
    window.apply(Action::Form(FormAction::Close));
    assert!(window.form().is_none());
    assert_eq!(window.detail().unwrap().name, "bank");
}

#[test]
fn escape_closes_an_untouched_form() {
    let mut window = Window::with_open_entry("form-escape");
    window.apply(Action::New);
    window.frame();
    window.frame();
    window.input(vec![key(egui::Key::Escape)]);
    assert!(window.form().is_none());
}

#[test]
fn enter_saves_the_form() {
    let mut window = Window::new("form-enter");
    window.type_new_password(PASSWORD, PASSWORD);
    window.apply(Action::New);
    window.fill("Mail", Secret::Password, "a-value");
    window.frame();
    window.frame();
    window.input(vec![key(egui::Key::Enter)]);
    assert!(window.form().is_none());
    assert_eq!(window.stored("Mail", Secret::Password), "a-value");
}

#[test]
fn locking_discards_the_form() {
    let mut window = Window::with_open_entry("form-lock");
    window.apply(Action::New);
    window.app.tick(&window.ctx, Instant::now() + IDLE * 2);
    assert!(matches!(window.app.screen, Screen::Unlock(_)));
}

fn open_vault(name: &str) -> Window {
    let mut window = Window::new(name);
    window.type_new_password(PASSWORD, PASSWORD);
    window
}

fn browser(window: &mut Window) -> &mut Browser {
    match &mut window.app.screen {
        Screen::Unlocked(browser) => browser,
        _ => panic!("the vault is not open"),
    }
}

fn change_password(window: &mut Window, current: &str, new: &str) {
    window.apply(Action::Page(PageAction::Go(Nav::Password)));
    let Page::Password(form) = &mut browser(window).page else {
        panic!("not on the password page");
    };
    type_into(&mut form.current, current);
    type_into(&mut form.new, new);
    type_into(&mut form.repeat, new);
    window.apply(Action::Page(PageAction::ChangePassword));
    window.wait();
    window.frame();
}

#[test]
fn changes_the_master_password_and_offers_to_delete_old_copies() {
    const NEW: &str = "harbor-violin-meadow-37";
    let mut window = open_vault("passwd");
    std::fs::write(window.dir.join("vault.cmv.v1"), b"old").unwrap();
    change_password(&mut window, "not-the-password-1", NEW);
    assert!(window.error().is_some());
    change_password(&mut window, PASSWORD, NEW);
    assert_eq!(window.error(), None);
    assert!(matches!(
        browser(&mut window).dialog,
        Some(Dialog::OldCopies(_))
    ));
    window.apply(Action::Page(PageAction::DeleteOldCopies));
    assert!(!window.dir.join("vault.cmv.v1").exists());
    window.apply(Action::Lock);
    window.unlock_with(NEW);
    assert!(matches!(window.app.screen, Screen::Unlocked(_)));
}

#[test]
fn saves_a_backup_and_restores_it_after_a_question() {
    let mut window = Window::with_open_entry("backup");
    window.entry_action(DetailAction::Close);
    // The extension is added, so the vault cannot be named as the target.
    window.app.save_backup(window.dir.join("vault.cmv"));
    let file = window.dir.join("vault.cmv.cmb");
    assert!(file.exists());
    window.apply(Action::Search);
    window.app.worker.session().unwrap().delete("bank").unwrap();
    window.apply(Action::Page(PageAction::Go(Nav::Backup)));
    window.apply(Action::Page(PageAction::Show(Dialog::Restore)));
    assert!(browser(&mut window).dialog.is_none());
    let Page::Backup(form) = &mut browser(&mut window).page else {
        panic!("not on the backup page");
    };
    form.file = Some(file);
    type_into(&mut form.password, PASSWORD);
    window.apply(Action::Page(PageAction::Show(Dialog::Restore)));
    window.frame();
    window.apply(Action::Page(PageAction::Restore));
    window.wait();
    assert_eq!(window.stored("bank", Secret::Password), "s3cret-value");
    assert!(matches!(browser(&mut window).page, Page::Entries));
}

#[test]
fn shortcuts_work_outside_text_fields() {
    let text = |t: &str| vec![egui::Event::Text(t.to_owned())];
    let mut window = Window::with_open_entry("keys");
    window.input(text("c"));
    assert_eq!(window.copied().as_deref(), Some("s3cret-value"));
    window.entry_action(DetailAction::Close);
    window.apply(Action::Page(PageAction::Go(Nav::Install)));
    window.input(vec![egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    assert!(matches!(browser(&mut window).page, Page::Entries));
    window.input(text("/"));
    window.frame();
    // Now in the search field: a letter is text, not a shortcut.
    window.input(text("n"));
    assert!(browser(&mut window).form.is_none());
    assert_eq!(browser(&mut window).query, "n");
}

#[test]
fn the_g_shortcut_opens_a_form_with_a_generated_password() {
    let mut window = open_vault("generate-key");
    window.frame();
    window.input(vec![egui::Event::Text("g".to_owned())]);
    assert!(window.form().is_some_and(|form| form.changed()));
}

/// Guards against the sidebar taking the whole window, which leaves the page blank.
#[test]
fn the_page_beside_the_sidebar_can_be_clicked() {
    let mut window = open_vault("layout");
    window.frame();
    let add = egui::pos2(836.0, 24.0);
    let button = |pressed| egui::Event::PointerButton {
        pos: add,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    window.input(vec![egui::Event::PointerMoved(add)]);
    window.input(vec![button(true)]);
    window.input(vec![button(false)]);
    assert!(window.form().is_some());
}

fn minimized() -> egui::RawInput {
    let mut input = egui::RawInput::default();
    let info = egui::ViewportInfo {
        minimized: Some(true),
        ..Default::default()
    };
    input.viewports.insert(egui::ViewportId::ROOT, info);
    input
}

/// What eframe does for a window that is not painted.
fn tick_minimized(window: &mut Window) {
    let app = &mut window.app;
    let _ = window
        .ctx
        .run_logic(&minimized(), |ctx| app.tick(ctx, Instant::now()));
}

#[test]
fn minimizing_does_nothing_until_it_is_chosen() {
    let mut window = Window::new("minimize-off");
    window.type_new_password(PASSWORD, PASSWORD);
    tick_minimized(&mut window);
    assert!(matches!(window.app.screen, Screen::Unlocked(_)));
}

#[test]
fn a_chosen_minimize_lock_closes_the_vault_and_keeps_the_copy_to_paste() {
    let mut window = Window::new("minimize-on");
    window.type_new_password(PASSWORD, PASSWORD);
    window.apply(Action::ToggleLockOnMinimize);
    let session = window.app.worker.session().unwrap();
    assert!(session.lock_on_minimize());
    session
        .add(NewEntry {
            name: "mail".into(),
            password: Zeroizing::new("pasted-elsewhere".into()),
            ..NewEntry::default()
        })
        .unwrap();
    session.copy_secret("mail", Secret::Password).unwrap();

    tick_minimized(&mut window);

    assert!(matches!(window.app.screen, Screen::Unlock(_)));
    let session = window.app.worker.session().unwrap();
    assert!(session.check_unlocked().is_err());
    assert!(session.clipboard_due().is_some());
    assert_eq!(
        window.clipboard.0.lock().unwrap().as_deref(),
        Some("pasted-elsewhere")
    );
}

#[test]
fn the_window_asks_to_be_left_out_of_screen_captures() {
    let window = Window::new("capture");
    let mut output = window.ctx.run_ui(egui::RawInput::default(), |_| {});
    output.textures_delta.clear();
    assert!(output.viewport_output[&egui::ViewportId::ROOT]
        .commands
        .contains(&egui::ViewportCommand::ContentProtected(true)));
}

#[test]
fn closing_the_form_drops_what_the_text_boxes_remember() {
    let mut window = Window::new("forget");
    window.type_new_password(PASSWORD, PASSWORD);
    let remembered = egui::Id::unique("a-text-box");
    window.apply(Action::New);
    window.frame();
    egui::text_edit::TextEditState::default().store(&window.ctx, remembered);

    window.apply(Action::Lock);
    window.frame();

    assert!(egui::text_edit::TextEditState::load(&window.ctx, remembered).is_none());
}

#[test]
fn an_old_vault_is_used_only_when_chosen() {
    for use_old in [true, false] {
        let mut window = Window::new(if use_old { "old-yes" } else { "old-no" });
        window.type_new_password(PASSWORD, PASSWORD);
        window.apply(Action::Lock);
        let old = window.dir.join("vault.cmv");
        let new = window.dir.join("new").join("vault.cmv");
        let location = Location {
            vault: new.clone(),
            old: Some(old.clone()),
        };
        window.app.set_location(location, None);
        window.frame();
        assert!(matches!(window.app.screen, Screen::Found(_)));
        assert!(!new.parent().unwrap().exists());

        window.apply(if use_old {
            Action::UseOldVault
        } else {
            Action::UseNewVault
        });
        window.frame();
        assert!(window.app.instance.is_some());
        if use_old {
            assert!(matches!(window.app.screen, Screen::Unlock(_)));
            assert_eq!(window.app.places.vault, old);
        } else {
            assert!(matches!(window.app.screen, Screen::Start));
            assert_eq!(window.app.places.vault, new);
        }
        assert!(old.exists() && !new.exists());
    }
}

fn click_at(window: &mut Window, pos: egui::Pos2) {
    window.input(vec![egui::Event::PointerMoved(pos)]);
    window.input(vec![click(pos, true)]);
    window.input(vec![click(pos, false)]);
}

#[test]
fn a_row_copies_without_opening_and_the_copy_is_cleared() {
    let mut window = Window::with_open_entry("row-copy");
    window.entry_action(DetailAction::Close);
    window.frame();
    // The copy button at the right end of the first row.
    click_at(&mut window, egui::pos2(847.0, 120.0));
    assert_eq!(window.copied().as_deref(), Some("s3cret-value"));
    assert!(window.detail().is_none());
    window
        .app
        .tick(&window.ctx, Instant::now() + Duration::from_secs(21));
    assert_eq!(window.copied(), None);

    // The rest of the row still opens the entry.
    click_at(&mut window, egui::pos2(500.0, 120.0));
    assert!(window.detail().is_some());
}

/// Asks the window to close; true when it refused.
fn close_is_refused(window: &mut Window) -> bool {
    let mut input = egui::RawInput::default();
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    let (app, ctx) = (&mut window.app, &window.ctx);
    let mut output = ctx.run_ui(input, |ui| {
        app.tick(ui.ctx(), Instant::now());
        app.draw(ui, None);
    });
    output.textures_delta.clear();
    output.viewport_output[&egui::ViewportId::ROOT]
        .commands
        .contains(&egui::ViewportCommand::CancelClose)
}

#[test]
fn closing_asks_only_when_something_typed_would_be_lost() {
    let mut window = Window::new("close-asks");
    assert!(!close_is_refused(&mut window));

    let mut form = crate::gui::screens::CreateForm::default();
    form.password.set("typed");
    window.app.screen = Screen::Create(form);
    assert!(close_is_refused(&mut window));
    assert!(window.app.closing == Closing::Asking);

    window.app.closing = Closing::Confirmed;
    assert!(!close_is_refused(&mut window));

    // The automatic lock still works while the question is open.
    window.app.closing = Closing::Asking;
    window.app.tick(&window.ctx, Instant::now() + IDLE + IDLE);
    assert!(!window.app.screen.holds_something());
    assert!(window.app.closing == Closing::No);
}

/// The window's question is drawn over the form, and Esc answers only the question.
#[test]
fn escape_on_the_close_question_leaves_the_form_as_it_was() {
    let mut window = Window::new("close-esc");
    window.app.screen = Screen::Unlocked(Browser::default());
    if let Screen::Unlocked(browser) = &mut window.app.screen {
        let mut form = crate::gui::form::EntryForm::add();
        form.fields.name = "typed".to_owned();
        browser.form = Some(Box::new(form));
    }
    window.frame();
    assert!(close_is_refused(&mut window));
    window.frame();
    window.input(vec![egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    assert!(window.app.closing == Closing::No);
    assert!(
        matches!(&window.app.screen, Screen::Unlocked(b) if b.form.as_ref().is_some_and(|f| f.changed()))
    );
    // Nothing else was asked: a second frame finds the form, not "Discard what you typed?".
    window.frame();
    assert!(close_is_refused(&mut window));
}
