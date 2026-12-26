use super::*;
use crate::clipboard::test_support::Fake;
use crate::clipboard::Clipboard;
use crate::qr;
use crate::vault;
use crate::vault::test_support::{scratch_dir, FAST};
use std::path::PathBuf;
use std::time::Duration;

const MASTER: &str = "test-master-12345";
/// A password the strength check accepts, for creating a vault and for a new master password.
const STRONG: &str = "meja biru terbang ke pasar";

/// A session with a fake clipboard; its content can be inspected through the returned `Fake`.
fn new_session(path: PathBuf) -> (Session, Fake) {
    let fake = Fake::default();
    let clipboard = Clipboard::with_board(Box::new(fake.clone()), Duration::from_secs(20));
    (
        Session::new(path, clipboard, Duration::from_secs(300)),
        fake,
    )
}

fn call(session: &mut Session, endpoint: &str, body: Value) -> Reply {
    handle(session, endpoint, body.to_string().as_bytes())
}

/// A locked session on an empty test vault; the test folder is returned for cleanup.
fn locked_session(name: &str) -> (Session, PathBuf) {
    let dir = scratch_dir(name);
    let path = dir.join("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    (new_session(path).0, dir)
}

fn unlocked_session(name: &str) -> (Session, PathBuf) {
    let (mut session, dir) = locked_session(name);
    let reply = call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    assert_eq!(reply.status, 200);
    (session, dir)
}

fn add(session: &mut Session, name: &str, password: &str) -> Reply {
    call(
        session,
        "/api/add",
        json!({ "name": name, "username": "budi", "url": "https://example.test", "password": password }),
    )
}

#[test]
fn locked_vault_rejects_every_vault_command() {
    let (mut session, dir) = locked_session("api-locked");
    for endpoint in [
        "/api/entries",
        "/api/entry",
        "/api/password",
        "/api/secret-key",
        "/api/add",
        "/api/edit",
        "/api/delete",
    ] {
        let reply = call(
            &mut session,
            endpoint,
            json!({ "name": "x", "password": "y" }),
        );
        assert_eq!(reply.status, 401, "{endpoint}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn wrong_password_is_rejected_without_echoing_it() {
    let (mut session, dir) = locked_session("api-wrong");
    let reply = call(
        &mut session,
        "/api/unlock",
        json!({ "password": "wrong-on-purpose-123" }),
    );
    assert_eq!(reply.status, 401);
    assert!(!reply.body.to_string().contains("wrong-on-purpose-123"));
    assert_eq!(call(&mut session, "/api/entries", json!({})).status, 401);

    let reply = call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    assert_eq!((reply.status, reply.body["count"].as_u64()), (200, Some(0)));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn add_search_view_edit_delete_cycle_is_saved_to_disk() {
    let (mut session, dir) = unlocked_session("api-cycle");
    assert_eq!(add(&mut session, " bank ", "secret-one").status, 200);
    assert_eq!(add(&mut session, "email", "secret-two").status, 200);
    assert_eq!(add(&mut session, "BANK", "x").status, 409);
    assert_eq!(add(&mut session, "empty", "").status, 400);

    // Lists and details never contain the password.
    let list = call(&mut session, "/api/entries", json!({ "query": "" }));
    assert_eq!(list.body["entries"][0]["name"], "bank");
    assert_eq!(list.body["entries"].as_array().unwrap().len(), 2);
    let detail = call(&mut session, "/api/entry", json!({ "name": "BANK" }));
    assert_eq!(detail.body["username"], "budi");
    for body in [&list.body, &detail.body] {
        assert!(!body.to_string().contains("secret"));
    }
    let found = call(&mut session, "/api/entries", json!({ "query": "email" }));
    assert_eq!(found.body["entries"].as_array().unwrap().len(), 1);

    let password = call(&mut session, "/api/password", json!({ "name": "bank" }));
    assert_eq!(password.body["password"], "secret-one");

    // Empty password = not replaced; empty username clears the username.
    let edit = call(
        &mut session,
        "/api/edit",
        json!({ "name": "bank", "rename": "main-bank", "username": "", "password": "" }),
    );
    assert_eq!(edit.body["name"], "main-bank");
    let password = call(
        &mut session,
        "/api/password",
        json!({ "name": "main-bank" }),
    );
    assert_eq!(password.body["password"], "secret-one");
    let edit = call(
        &mut session,
        "/api/edit",
        json!({ "name": "main-bank", "password": "brand-new" }),
    );
    assert_eq!(edit.status, 200);

    assert_eq!(
        call(&mut session, "/api/delete", json!({ "name": "email" })).status,
        200
    );
    assert_eq!(
        call(&mut session, "/api/delete", json!({ "name": "email" })).status,
        404
    );

    // What is written to disk matches what the session sees.
    let on_disk = vault::open(&dir.join("vault.cmv"), MASTER).unwrap();
    assert_eq!(on_disk.data.entries.len(), 1);
    assert_eq!(on_disk.data.entries[0].name, "main-bank");
    assert_eq!(on_disk.data.entries[0].username, "");
    assert_eq!(on_disk.data.entries[0].password, "brand-new");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn malformed_requests_are_rejected_with_a_generic_message() {
    let (mut session, dir) = unlocked_session("api-malformed");
    for body in [
        &b"not json"[..],
        br#"{"name":"x","username":5,"password":"leaked-secret"}"#,
    ] {
        let reply = handle(&mut session, "/api/add", body);
        assert_eq!(reply.status, 400);
        assert_eq!(reply.body["error"], "invalid request");
    }
    assert_eq!(call(&mut session, "/api/no-such", json!({})).status, 404);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn password_and_pin_generator() {
    let mut session = new_session(PathBuf::from("unused.cmv")).0;
    let everything =
        json!({ "length": 16, "lower": true, "upper": true, "digits": true, "symbols": true });
    let reply = call(&mut session, "/api/generate", everything);
    let password = reply.body["password"].as_str().unwrap();
    assert_eq!(password.chars().count(), 16);
    // CP22 removed "Easy to type" from the page: the reply carries no spaced copy of the password.
    assert!(reply.body.get("display").is_none());

    let pin = call(
        &mut session,
        "/api/generate",
        json!({ "pin": true, "length": 6, "lower": false, "upper": false, "digits": true, "symbols": false }),
    );
    let pin = pin.body["password"].as_str().unwrap();
    assert!(pin.len() == 6 && pin.chars().all(|c| c.is_ascii_digit()));

    // The Japanese options are optional in the request: kanji alone gives only kanji.
    let kanji = json!({ "length": 12, "lower": false, "upper": false, "digits": false, "symbols": false, "kanji": true });
    let reply = call(&mut session, "/api/generate", kanji);
    let password = reply.body["password"].as_str().unwrap();
    assert_eq!(password.chars().count(), 12);
    assert!(password
        .chars()
        .all(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)));
    assert_eq!(reply.body["bits"], 133.0);

    let no_types =
        json!({ "length": 16, "lower": false, "upper": false, "digits": false, "symbols": false });
    assert_eq!(call(&mut session, "/api/generate", no_types).status, 400);
}

#[test]
fn quit_locks_and_asks_the_server_to_stop() {
    let (mut session, dir) = unlocked_session("api-quit");
    let reply = call(&mut session, "/api/quit", json!({}));
    assert!(reply.quit);
    assert_eq!(call(&mut session, "/api/entries", json!({})).status, 401);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn failing_to_save_locks_the_session() {
    let (mut session, dir) = unlocked_session("api-save-failure");
    // The vault folder is replaced by a plain file, so saving is certain to fail.
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::write(&dir, b"not a folder").unwrap();
    let reply = add(&mut session, "bank", "secret-one");
    assert_eq!(reply.status, 500);
    assert!(reply.body["error"]
        .as_str()
        .unwrap()
        .contains("locked again"));
    assert_eq!(call(&mut session, "/api/entries", json!({})).status, 401);
    std::fs::remove_file(&dir).unwrap();
}

#[test]
fn changing_the_master_password_updates_vault_and_bak() {
    const NEW: &str = STRONG;
    let (mut session, dir) = unlocked_session("api-passwd");
    assert_eq!(add(&mut session, "bank", "secret-one").status, 200);

    let wrong = json!({ "current": "not-this-one-1", "new": NEW });
    assert_eq!(call(&mut session, "/api/passwd", wrong).status, 401);
    let short = json!({ "current": MASTER, "new": "short" });
    assert_eq!(call(&mut session, "/api/passwd", short).status, 400);
    let same = json!({ "current": MASTER, "new": MASTER });
    assert_eq!(call(&mut session, "/api/passwd", same).status, 400);

    let reply = call(
        &mut session,
        "/api/passwd",
        json!({ "current": MASTER, "new": NEW }),
    );
    assert_eq!(reply.status, 200);
    // The next save uses the new password, not the old one.
    assert_eq!(add(&mut session, "email", "secret-two").status, 200);

    let path = dir.join("vault.cmv");
    for file in [path.clone(), dir.join("vault.cmv.bak")] {
        assert!(vault::open(&file, MASTER).is_err());
    }
    assert_eq!(vault::open(&path, NEW).unwrap().data.entries.len(), 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn unlock_reports_the_idle_limit() {
    let (mut session, dir) = locked_session("api-idle");
    let reply = call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    assert_eq!(reply.body["idle_seconds"], 300);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn copy_through_the_server_and_automatic_clearing() {
    let dir = scratch_dir("api-copy");
    let path = dir.join("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let (mut session, board) = new_session(path);

    // Locked: nothing may be copied.
    let reply = call(&mut session, "/api/copy", json!({ "text": "x" }));
    assert_eq!(
        (reply.status, board.0.lock().unwrap().is_none()),
        (401, true)
    );
    // Locked comes first, even for a request that names nothing to copy.
    assert_eq!(call(&mut session, "/api/copy", json!({})).status, 401);

    call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    add(&mut session, "bank", "secret-one");
    let reply = call(&mut session, "/api/copy", json!({ "name": "BANK" }));
    assert_eq!(
        (reply.status, reply.body["clear_seconds"].as_u64()),
        (200, Some(20))
    );
    assert_eq!(board.0.lock().unwrap().as_deref(), Some("secret-one"));
    assert!(!reply.body.to_string().contains("secret"));

    let reply = call(
        &mut session,
        "/api/copy",
        json!({ "text": "from-generator" }),
    );
    assert_eq!(reply.status, 200);
    assert_eq!(board.0.lock().unwrap().as_deref(), Some("from-generator"));

    // Exactly one of `name` or `text`; a name that does not exist is rejected.
    for body in [json!({}), json!({ "name": "bank", "text": "x" })] {
        assert_eq!(call(&mut session, "/api/copy", body).status, 400);
    }
    assert_eq!(
        call(&mut session, "/api/copy", json!({ "name": "no-such" })).status,
        404
    );

    // When the time comes it is cleared. Locking also clears a clipboard that still holds a copy.
    let due = session.clipboard_due().unwrap();
    session.tick(due);
    assert!(board.0.lock().unwrap().is_none());
    call(&mut session, "/api/copy", json!({ "text": "again" }));
    call(&mut session, "/api/quit", json!({}));
    assert!(board.0.lock().unwrap().is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn qr_holds_only_the_password_and_needs_an_open_vault() {
    let (mut session, dir) = locked_session("api-qr");
    assert_eq!(
        call(&mut session, "/api/qr", json!({ "name": "bank" })).status,
        401
    );
    call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    add(&mut session, "bank", "secret-one");

    let reply = call(&mut session, "/api/qr", json!({ "name": "bank" }));
    let width = reply.body["width"].as_u64().unwrap() as usize;
    let dark = reply.body["dark"].as_str().unwrap();
    assert_eq!(dark.len(), width * width);
    assert_eq!(dark, qr::modules("secret-one").unwrap().1);
    assert_eq!(
        call(&mut session, "/api/qr", json!({ "name": "x" })).status,
        404
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn repeated_wrong_passwords_give_429_during_the_delay() {
    let (mut session, dir) = locked_session("api-delay");
    let wrong = json!({ "password": "wrong-on-purpose-123" });
    for _ in 0..2 {
        assert_eq!(call(&mut session, "/api/unlock", wrong.clone()).status, 401);
    }
    assert_eq!(call(&mut session, "/api/unlock", wrong.clone()).status, 401);
    // The third failure triggers the delay: even the right password gets 429 in the meantime.
    let reply = call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    assert_eq!(reply.status, 429);
    assert!(reply.body["error"].as_str().unwrap().contains("seconds"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn status_tells_whether_a_vault_exists() {
    let dir = scratch_dir("api-status");
    let path = dir.join("vault.cmv");
    let mut session = new_session(path.clone()).0;
    assert_eq!(
        call(&mut session, "/api/status", json!({})).body["exists"],
        false
    );
    vault::create(&path, MASTER, FAST).unwrap();
    assert_eq!(
        call(&mut session, "/api/status", json!({})).body["exists"],
        true
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_new_vault_is_created_from_the_page_and_opened() {
    let dir = scratch_dir("api-create");
    // The folder does not exist yet either, as on a fresh USB stick.
    let path = dir.join("vault").join("vault.cmv");
    let mut session = new_session(path.clone()).0;
    session.unlock_target = Duration::from_millis(1);

    let short = call(&mut session, "/api/create", json!({ "password": "short" }));
    assert_eq!(short.status, 400);
    assert!(!path.exists());

    let reply = call(&mut session, "/api/create", json!({ "password": STRONG }));
    assert_eq!(reply.status, 200);
    assert_eq!(reply.body["count"], 0);
    assert_eq!(reply.body["idle_seconds"], 300);
    assert!(!reply.body.to_string().contains(STRONG));

    // The vault is open already, and what is added is saved with the same master password.
    assert_eq!(add(&mut session, "bank", "secret-one").status, 200);
    let on_disk = vault::open(&path, STRONG).unwrap();
    assert_eq!(on_disk.data.entries.len(), 1);
    assert_eq!(on_disk.file_version(), vault::FORMAT_VERSION);

    // An existing vault is never replaced.
    let again = call(&mut session, "/api/create", json!({ "password": STRONG }));
    assert_eq!(again.status, 409);
    assert_eq!(vault::open(&path, STRONG).unwrap().data.entries.len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_theme_is_kept_next_to_the_vault_and_needs_no_open_vault() {
    let (mut session, dir) = locked_session("api-theme");
    let theme =
        |session: &mut Session| call(session, "/api/settings", json!({})).body["theme"].clone();
    assert_eq!(theme(&mut session), "system");

    let reply = call(&mut session, "/api/theme", json!({ "theme": "dark" }));
    assert_eq!((reply.status, &reply.body["theme"]), (200, &json!("dark")));
    assert_eq!(theme(&mut session), "dark");
    assert!(dir.join("vault.cmv.settings").exists());

    // An unknown value is a mistake in the request and changes nothing.
    assert_eq!(
        call(&mut session, "/api/theme", json!({ "theme": "purple" })).status,
        400
    );
    assert_eq!(theme(&mut session), "dark");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn failing_to_save_the_theme_is_reported_but_does_not_lock_the_vault() {
    let (mut session, dir) = unlocked_session("api-theme-failure");
    std::fs::remove_file(dir.join("vault.cmv")).unwrap();
    std::fs::remove_dir(&dir).unwrap_or_default();
    let reply = call(&mut session, "/api/theme", json!({ "theme": "light" }));
    assert_eq!(reply.status, 500);
    assert!(reply.body["error"]
        .as_str()
        .unwrap()
        .contains("could not save"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn service_is_saved_listed_edited_and_cleared() {
    let (mut session, dir) = unlocked_session("api-service");
    let added = call(
        &mut session,
        "/api/add",
        json!({ "name": "work", "service": " GitHub ", "password": "pw-1" }),
    );
    assert_eq!(added.status, 200);
    assert_eq!(add(&mut session, "bank", "pw-2").status, 200);

    let list = call(&mut session, "/api/entries", json!({}));
    let services: Vec<&str> = list.body["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["service"].as_str().unwrap())
        .collect();
    assert_eq!(services, ["", "GitHub"]);
    let found = call(&mut session, "/api/entries", json!({ "query": "github" }));
    assert_eq!(found.body["entries"].as_array().unwrap().len(), 1);

    let edit = |session: &mut Session, service: &str| {
        let body = json!({ "name": "work", "service": service });
        assert_eq!(call(session, "/api/edit", body).status, 200);
        call(session, "/api/entry", json!({ "name": "work" })).body["service"].clone()
    };
    assert_eq!(edit(&mut session, "Gmail"), "Gmail");
    assert_eq!(edit(&mut session, ""), "");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_too_long_service_is_rejected() {
    let (mut session, dir) = unlocked_session("api-service-long");
    let reply = call(
        &mut session,
        "/api/add",
        json!({ "name": "work", "service": "x".repeat(101), "password": "pw" }),
    );
    assert_eq!(reply.status, 400);
    assert_eq!(
        call(&mut session, "/api/entries", json!({})).body["entries"],
        json!([])
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The backup the session makes for its open vault, as bytes' base64 text.
fn backup_file(session: &mut Session) -> String {
    let reply = call(session, "/api/backup", json!({}));
    assert_eq!(reply.status, 200);
    reply.body["file"].as_str().unwrap().to_string()
}

#[test]
fn backup_needs_an_open_vault() {
    let (mut session, dir) = locked_session("api-backup-locked");
    assert_eq!(call(&mut session, "/api/backup", json!({})).status, 401);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn restore_brings_back_deleted_entries_and_keeps_the_replaced_vault() {
    let (mut session, dir) = unlocked_session("api-restore");
    add(&mut session, "bank", "secret-1");
    let file = backup_file(&mut session);
    call(&mut session, "/api/delete", json!({ "name": "bank" }));
    add(&mut session, "email", "secret-2");

    let reply = call(
        &mut session,
        "/api/restore",
        json!({ "file": file, "password": MASTER }),
    );
    assert_eq!((reply.status, reply.body["count"].as_u64()), (200, Some(1)));
    let kept = std::path::PathBuf::from(reply.body["kept"].as_str().unwrap());
    assert!(kept.exists());

    // The session shows the restored contents and keeps working.
    let reply = call(&mut session, "/api/entries", json!({}));
    assert_eq!(reply.body["entries"][0]["name"], "bank");
    assert_eq!(reply.body["entries"].as_array().unwrap().len(), 1);
    assert_eq!(add(&mut session, "again", "secret-3").status, 200);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn restore_with_the_wrong_password_or_a_bad_file_changes_nothing() {
    let (mut session, dir) = unlocked_session("api-restore-bad");
    add(&mut session, "bank", "secret-1");
    let file = backup_file(&mut session);
    let vault_path = dir.join("vault.cmv");
    let before = std::fs::read(&vault_path).unwrap();

    let reply = call(
        &mut session,
        "/api/restore",
        json!({ "file": file, "password": "wrong-on-purpose-123" }),
    );
    assert_eq!(reply.status, 400);
    assert!(!reply.body.to_string().contains("wrong-on-purpose-123"));

    for bad in ["not base64!", "Zm9vYmFy"] {
        let reply = call(
            &mut session,
            "/api/restore",
            json!({ "file": bad, "password": MASTER }),
        );
        assert_eq!(reply.status, 400, "{bad}");
    }
    assert_eq!(std::fs::read(&vault_path).unwrap(), before);
    assert_eq!(call(&mut session, "/api/entries", json!({})).status, 200);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn restore_replaces_a_locked_vault_only_when_there_is_none() {
    let (mut session, dir) = unlocked_session("api-restore-locked");
    let file = backup_file(&mut session);
    session.lock();

    // A vault exists and is locked: it cannot be replaced without unlocking it first.
    let request = json!({ "file": file, "password": MASTER });
    assert_eq!(
        call(&mut session, "/api/restore", request.clone()).status,
        401
    );

    // A new flash drive has no vault: the backup creates it and opens it.
    std::fs::remove_file(dir.join("vault.cmv")).unwrap();
    let reply = call(&mut session, "/api/restore", request);
    assert_eq!((reply.status, reply.body["kept"].is_null()), (200, true));
    assert_eq!(call(&mut session, "/api/entries", json!({})).status, 200);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn install_needs_an_open_vault() {
    let (mut session, dir) = locked_session("api-install-locked");
    let body = json!({ "target": dir.display().to_string() });
    assert_eq!(call(&mut session, "/api/install", body).status, 401);
    // Nothing was written to the target.
    assert!(!dir.join("cm.exe").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn install_rejects_a_missing_folder_and_an_empty_target() {
    let (mut session, dir) = unlocked_session("api-install-bad-target");

    for target in [dir.join("missing").display().to_string(), String::new()] {
        let reply = call(&mut session, "/api/install", json!({ "target": target }));
        assert_eq!(reply.status, 400, "{target:?}: {}", reply.body);
    }
    assert_eq!(call(&mut session, "/api/install", json!({})).status, 400);
    std::fs::remove_dir_all(&dir).unwrap();
}

fn add_with_key(session: &mut Session, name: &str, password: &str, key: &str) -> Reply {
    call(
        session,
        "/api/add",
        json!({ "name": name, "password": password, "secret_key": key }),
    )
}

#[test]
fn a_secret_key_is_cleaned_kept_apart_and_never_listed() {
    let (mut session, dir) = unlocked_session("api-key");
    // Pasted in groups, with a trailing line break: stored as one run.
    assert_eq!(
        add_with_key(&mut session, "wa", "", "AB12 cd34-EF56\n").status,
        200
    );

    let detail = call(&mut session, "/api/entry", json!({ "name": "wa" }));
    assert_eq!(
        (
            detail.body["has_password"].clone(),
            detail.body["has_key"].clone()
        ),
        (json!(false), json!(true))
    );
    let list = call(&mut session, "/api/entries", json!({ "query": "" }));
    for body in [&detail.body, &list.body] {
        assert!(!body.to_string().to_lowercase().contains("ab12"));
    }
    // The key is not searched.
    let found = call(&mut session, "/api/entries", json!({ "query": "cd34" }));
    assert_eq!(found.body["entries"].as_array().unwrap().len(), 0);

    let key = call(&mut session, "/api/secret-key", json!({ "name": "WA" }));
    assert_eq!(key.body["secret_key"], "AB12cd34EF56");
    let on_disk = vault::open(&dir.join("vault.cmv"), MASTER).unwrap();
    assert_eq!(on_disk.data.entries[0].secret_key, "AB12cd34EF56");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_entry_needs_a_password_or_a_secret_key_and_the_key_is_checked() {
    let (mut session, dir) = unlocked_session("api-key-rules");
    assert_eq!(add_with_key(&mut session, "none", "", "").status, 400);
    assert_eq!(
        add_with_key(&mut session, "long", "", &"a".repeat(257)).status,
        400
    );
    assert_eq!(
        add_with_key(&mut session, "ctl", "", "ab\u{1}cd").status,
        400
    );
    assert_eq!(
        add_with_key(&mut session, "max", "", &"a".repeat(256)).status,
        200
    );
    let too_long = add_with_key(&mut session, "long", "", &"b".repeat(300));
    assert!(!too_long.body.to_string().contains("bbbb"));

    // Removing the only secret fails and changes nothing; with a password it works.
    let clear = json!({ "name": "max", "clear_secret_key": true });
    assert_eq!(call(&mut session, "/api/edit", clear.clone()).status, 400);
    let kept = call(&mut session, "/api/secret-key", json!({ "name": "max" }));
    assert_eq!(kept.body["secret_key"].as_str().unwrap().len(), 256);
    let both = json!({ "name": "max", "secret_key": "x", "clear_secret_key": true });
    assert_eq!(call(&mut session, "/api/edit", both).status, 400);
    call(
        &mut session,
        "/api/edit",
        json!({ "name": "max", "password": "pw" }),
    );
    assert_eq!(call(&mut session, "/api/edit", clear).status, 200);
    let detail = call(&mut session, "/api/entry", json!({ "name": "max" }));
    assert_eq!(detail.body["has_key"], false);

    // An empty key in an edit means "unchanged", a new one replaces the old.
    add_with_key(&mut session, "two", "pw", "1111");
    call(
        &mut session,
        "/api/edit",
        json!({ "name": "two", "secret_key": "" }),
    );
    let key = |session: &mut Session| {
        call(session, "/api/secret-key", json!({ "name": "two" })).body["secret_key"].clone()
    };
    assert_eq!(key(&mut session), "1111");
    call(
        &mut session,
        "/api/edit",
        json!({ "name": "two", "secret_key": "22 22" }),
    );
    assert_eq!(key(&mut session), "2222");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn copy_can_target_the_secret_key() {
    let dir = scratch_dir("api-copy-key");
    let path = dir.join("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let (mut session, board) = new_session(path);
    call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    add_with_key(&mut session, "both", "the-password", "thekey");
    add_with_key(&mut session, "key-only", "", "onlykey");

    let copy = |session: &mut Session, name: &str, field: Value| {
        call(
            session,
            "/api/copy",
            json!({ "name": name, "field": field }),
        )
    };
    assert_eq!(copy(&mut session, "both", json!("secret_key")).status, 200);
    assert_eq!(board.0.lock().unwrap().as_deref(), Some("thekey"));
    assert_eq!(copy(&mut session, "both", json!("password")).status, 200);
    assert_eq!(board.0.lock().unwrap().as_deref(), Some("the-password"));
    // Nothing to copy, or an unknown field: refused, and the clipboard keeps what it had.
    assert_eq!(
        copy(&mut session, "key-only", json!("password")).status,
        400
    );
    assert_eq!(copy(&mut session, "both", json!("notes")).status, 400);
    assert_eq!(board.0.lock().unwrap().as_deref(), Some("the-password"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_icon_is_stored_checked_and_listed() {
    let (mut session, dir) = unlocked_session("api-icon");
    let with_icon = |session: &mut Session, name: &str, icon: &str| {
        call(
            session,
            "/api/add",
            json!({ "name": name, "password": "pw", "icon": icon }),
        )
    };
    assert_eq!(with_icon(&mut session, "gh", "github").status, 200);
    for bad in ["GitHub", "git hub", "a/b", &"a".repeat(41)] {
        assert_eq!(with_icon(&mut session, "bad", bad).status, 400, "{bad}");
    }
    let list = call(&mut session, "/api/entries", json!({}));
    assert_eq!(list.body["entries"][0]["icon"], "github");
    call(
        &mut session,
        "/api/edit",
        json!({ "name": "gh", "icon": "" }),
    );
    let detail = call(&mut session, "/api/entry", json!({ "name": "gh" }));
    assert_eq!(detail.body["icon"], "");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn email_and_pin_are_stored_and_each_secret_can_be_removed() {
    let (mut session, _) = unlocked_session("email-pin");
    let added = call(
        &mut session,
        "/api/add",
        json!({ "name": "atm", "email": " budi@example.com ", "password": "pw", "pin": "4821" }),
    );
    assert_eq!(added.status, 200);

    let details = call(&mut session, "/api/entry", json!({ "name": "atm" })).body;
    assert_eq!(details["email"], "budi@example.com");
    assert_eq!(details["has_pin"], true);
    assert!(!details.to_string().contains("4821"));
    let pin = call(&mut session, "/api/pin", json!({ "name": "atm" })).body;
    assert_eq!(pin["pin"], "4821");
    let found = call(
        &mut session,
        "/api/entries",
        json!({ "query": "example.com" }),
    )
    .body;
    assert_eq!(found["entries"].as_array().unwrap().len(), 1);
    let by_pin = call(&mut session, "/api/entries", json!({ "query": "4821" })).body;
    assert!(by_pin["entries"].as_array().unwrap().is_empty());

    let edit = |session: &mut Session, body: Value| call(session, "/api/edit", body).status;
    // An empty field keeps the secret; the flag removes it, but not the last one.
    assert_eq!(edit(&mut session, json!({ "name": "atm", "pin": "" })), 200);
    assert_eq!(
        edit(
            &mut session,
            json!({ "name": "atm", "pin": "1", "clear_pin": true })
        ),
        400
    );
    assert_eq!(
        edit(
            &mut session,
            json!({ "name": "atm", "clear_password": true })
        ),
        200
    );
    assert_eq!(
        edit(&mut session, json!({ "name": "atm", "clear_pin": true })),
        400
    );
    let details = call(&mut session, "/api/entry", json!({ "name": "atm" })).body;
    assert_eq!(details["has_password"], false);
    assert_eq!(details["has_pin"], true);
}

#[test]
fn a_predictable_master_password_is_refused_on_create_and_change() {
    let dir = scratch_dir("api-weak-create");
    let path = dir.join("vault.cmv");
    let mut session = new_session(path.clone()).0;
    let weak = json!({ "password": "password1234" });
    let reply = call(&mut session, "/api/create", weak);
    assert_eq!(reply.status, 400);
    assert!(reply.body["error"]
        .as_str()
        .unwrap()
        .contains("common word"));
    assert!(!path.exists());

    let (mut session, dir_open) = unlocked_session("api-weak-change");
    let weak = json!({ "current": MASTER, "new": "password1234" });
    assert_eq!(call(&mut session, "/api/passwd", weak).status, 400);
    assert!(vault::open(&dir_open.join("vault.cmv"), MASTER).is_ok());
    std::fs::remove_dir_all(&dir_open).unwrap();
}

#[test]
fn a_passphrase_is_suggested_without_an_open_vault() {
    let (mut session, dir) = locked_session("api-passphrase");
    let reply = call(&mut session, "/api/passphrase", json!({}));
    assert_eq!(reply.status, 200);
    let phrase = reply.body["passphrase"].as_str().unwrap();
    assert_eq!(phrase.split(' ').count(), 5);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn old_copies_are_named_after_a_change_and_deleted_on_request() {
    let (mut session, dir) = unlocked_session("api-old-copies");
    std::fs::write(dir.join("vault.cmv.v3"), b"old").unwrap();

    let change = json!({ "current": MASTER, "new": STRONG });
    let reply = call(&mut session, "/api/passwd", change);
    assert_eq!(reply.body["old_copies"], json!(["vault.cmv.v3"]));
    assert!(dir.join("vault.cmv.v3").exists());

    let reply = call(&mut session, "/api/delete-old-copies", json!({}));
    assert_eq!(
        (reply.status, reply.body["deleted"].as_u64()),
        (200, Some(1))
    );
    assert!(!dir.join("vault.cmv.v3").exists());

    session.lock();
    let reply = call(&mut session, "/api/delete-old-copies", json!({}));
    assert_eq!(reply.status, 401);
    std::fs::remove_dir_all(&dir).unwrap();
}
