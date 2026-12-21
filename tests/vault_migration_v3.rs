// Integration tests: opening and upgrading a version 3 vault (the format before CP24). The
// fixture is a real version 3 file written by the 3.4.0 vault code, with test data only:
// master password MASTER, entries "bank" (service "Bank"), "whatsapp" (a secret key only), and
// "café-銀行" (a PIN that was stored as the password).

mod common;

use cm::vault::{self, Changes, FORMAT_VERSION};
use common::{Scratch, MASTER};
use std::fs;
use std::path::PathBuf;
use zeroize::Zeroizing;

const FIXTURE: &[u8] = include_bytes!("fixtures/v3-vault.cmv");

fn fixture_copy(scratch: &Scratch) -> PathBuf {
    let path = scratch.path("vault.cmv");
    fs::write(&path, FIXTURE).unwrap();
    path
}

#[test]
fn a_version_3_vault_opens_with_its_entries_and_empty_new_fields() {
    let scratch = Scratch::new("mig3-open");
    let path = fixture_copy(&scratch);
    let opened = vault::open(&path, MASTER).unwrap();

    assert_eq!(opened.file_version(), 3);
    assert_eq!(opened.data.entries.len(), 3);
    assert!(opened
        .data
        .entries
        .iter()
        .all(|e| e.email.is_empty() && e.pin.is_empty()));
    let key_only = &opened.data.entries[opened.data.position("whatsapp").unwrap()];
    assert_eq!(
        (key_only.secret_key.as_str(), key_only.icon.as_str()),
        ("AB12cd34EF56", "github")
    );
    // Reading alone writes nothing.
    assert_eq!(fs::read(&path).unwrap(), FIXTURE);
}

#[test]
fn the_first_save_keeps_the_original_and_an_old_pin_can_be_moved() {
    let scratch = Scratch::new("mig3-save");
    let path = fixture_copy(&scratch);
    let mut opened = vault::open(&path, MASTER).unwrap();
    let changes = Changes {
        email: Some("budi@example.com".to_string()),
        password: Some(Zeroizing::default()),
        pin: Some(Zeroizing::new("4821".to_string())),
        ..Changes::default()
    };
    opened.data.update("café-銀行", changes, 2).unwrap();

    let copy = vault::save(&path, &opened).unwrap();

    assert_eq!(copy, Some(scratch.path("vault.cmv.v3")));
    assert_eq!(fs::read(scratch.path("vault.cmv.v3")).unwrap(), FIXTURE);
    let upgraded = vault::open(&path, MASTER).unwrap();
    assert_eq!(upgraded.file_version(), FORMAT_VERSION);
    let moved = &upgraded.data.entries[upgraded.data.position("café-銀行").unwrap()];
    assert_eq!(
        (
            moved.email.as_str(),
            moved.password.as_str(),
            moved.pin.as_str()
        ),
        ("budi@example.com", "", "4821")
    );
}
