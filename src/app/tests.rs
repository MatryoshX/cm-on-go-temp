use super::*;
use crate::clipboard::test_support::Fake;
use crate::generator::Config;
use crate::vault::test_support::{scratch_dir, FAST};
use std::path::Path;
use zeroize::Zeroizing;

const MASTER: &str = "test-master-12345";

fn session_on(path: &Path) -> (Session, Fake) {
    let board = Fake::default();
    let clipboard = Clipboard::with_board(Box::new(board.clone()), Duration::from_secs(20));
    let session = Session::new(path.to_path_buf(), clipboard, Duration::from_secs(300));
    (session, board)
}

/// An unlocked session on an empty test vault; the test folder is returned for cleanup.
fn unlocked(name: &str) -> (Session, Fake, PathBuf) {
    let dir = scratch_dir(name);
    let path = dir.join("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let (mut session, board) = session_on(&path);
    session.unlock(MASTER).unwrap();
    (session, board, dir)
}

fn secret(text: &str) -> Zeroizing<String> {
    Zeroizing::new(text.to_string())
}

fn entry(name: &str, password: &str) -> NewEntry {
    NewEntry {
        name: name.to_string(),
        password: secret(password),
        ..NewEntry::default()
    }
}

fn replace_password(value: &str, clear: bool) -> EntryEdit {
    EntryEdit {
        password: SecretEdit {
            value: secret(value),
            clear,
        },
        ..EntryEdit::default()
    }
}

#[test]
fn a_locked_session_refuses_vault_actions() {
    let (mut session, board, dir) = unlocked("app-locked");
    session.lock();
    let refused = [
        session.entries("").err(),
        session.add(entry("bank", "pw")).err(),
        session.delete("bank").err(),
        session.copy_text("text").err(),
        session.backup().err(),
        session.delete_old_copies().err(),
        session.change_password(MASTER, "x").err(),
    ];
    for error in refused {
        assert_eq!(error.unwrap().kind, ErrorKind::Denied);
    }
    assert!(board.0.lock().unwrap().is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn entry_changes_are_saved_to_disk() {
    let (mut session, _, dir) = unlocked("app-entries");
    assert_eq!(session.add(entry(" bank ", "first")).unwrap(), "bank");
    session.add(entry("mail", "other")).unwrap();

    // An empty value keeps the secret, a new one replaces it.
    session.edit("bank", replace_password("", false)).unwrap();
    assert_eq!(session.secret("bank", Secret::Password).unwrap(), "first");
    session
        .edit("bank", replace_password("second", false))
        .unwrap();
    let error = session
        .edit("bank", replace_password("third", true))
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    session.delete("mail").unwrap();

    let on_disk = vault::open(&dir.join("vault.cmv"), MASTER).unwrap();
    assert_eq!(on_disk.data.entries.len(), 1);
    assert_eq!(on_disk.data.entries[0].password, "second");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_copied_secret_is_cleared_when_locking() {
    let (mut session, board, dir) = unlocked("app-copy");
    session.add(entry("bank", "pw-on-board")).unwrap();
    session.copy_secret("bank", Secret::Password).unwrap();
    assert_eq!(board.0.lock().unwrap().as_deref(), Some("pw-on-board"));
    assert!(session.clipboard_due().is_some());

    let error = session.copy_secret("bank", Secret::Pin).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    session.lock();
    assert!(board.0.lock().unwrap().is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_failed_save_locks_the_session() {
    let (mut session, _, dir) = unlocked("app-save-failure");
    // The vault folder is replaced by a plain file, so saving is certain to fail.
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::write(&dir, b"not a folder").unwrap();
    let error = session.add(entry("bank", "pw")).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Failed);
    assert!(error.message.contains("locked again"));
    assert_eq!(session.entries("").err().unwrap().kind, ErrorKind::Denied);
    std::fs::remove_file(&dir).unwrap();
}

#[test]
fn upgrading_an_older_vault_leaves_one_notice() {
    let dir = scratch_dir("app-upgrade");
    let path = dir.join("vault.cmv");
    std::fs::create_dir_all(&dir).unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/v3-vault.cmv");
    std::fs::copy(fixture, &path).unwrap();
    let (mut session, _) = session_on(&path);
    session.unlock(MASTER).unwrap();
    assert!(session.take_notices().is_empty());

    session.add(entry("new", "pw")).unwrap();
    let notices = session.take_notices();
    assert_eq!(notices.len(), 1);
    assert!(notices[0].contains("vault.cmv.v3"));
    assert!(session.take_notices().is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_backup_restores_into_a_new_drive_but_not_over_a_locked_vault() {
    let (mut session, _, dir) = unlocked("app-restore");
    session.add(entry("bank", "pw")).unwrap();
    let (file, entries) = session.backup().unwrap();
    assert_eq!(entries, 1);
    session.lock();
    let error = session.restore(&file, MASTER).err().unwrap();
    assert_eq!(error.kind, ErrorKind::Denied);

    std::fs::remove_file(dir.join("vault.cmv")).unwrap();
    let restored = session.restore(&file, MASTER).unwrap();
    assert_eq!((restored.entries, restored.kept), (1, None));
    assert_eq!(session.secret("bank", Secret::Password).unwrap(), "pw");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn generated_results_carry_their_strength() {
    let generated = generate_password(&Config::default()).unwrap();
    assert_eq!(generated.value.chars().count(), 20);
    assert_eq!(generated.label, "very strong");
    let pin = generate_pin(6).unwrap();
    assert_eq!((pin.value.len(), pin.label), (6, "weak"));
    assert_eq!(generate_pin(1).err().unwrap().kind, ErrorKind::Invalid);
}
