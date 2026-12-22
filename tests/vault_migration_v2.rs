// Integration tests: opening and upgrading a version 2 vault (the format before CP17). The
// fixture is a real version 2 file written by program version 2.2.0, with test data only:
// master password MASTER, entries "bank" (service "Bank"), "email", and "café-銀行".

mod common;

use cm::vault::{self, FORMAT_VERSION};
use common::{entry, Scratch, MASTER};
use std::fs;
use std::path::PathBuf;

const FIXTURE: &[u8] = include_bytes!("fixtures/v2-vault.cmv");

/// Version number stored in a vault file (bytes 8 and 9, little-endian).
fn version_of(file: &[u8]) -> u16 {
    u16::from_le_bytes([file[8], file[9]])
}

fn fixture_copy(scratch: &Scratch) -> PathBuf {
    let path = scratch.path("vault.cmv");
    fs::write(&path, FIXTURE).unwrap();
    path
}

#[test]
fn the_fixture_is_really_version_2() {
    assert_eq!(version_of(FIXTURE), 2);
    assert_ne!(FORMAT_VERSION, 2);
}

#[test]
fn a_version_2_vault_opens_with_all_its_entries_and_empty_new_fields() {
    let scratch = Scratch::new("mig2-open");
    let path = fixture_copy(&scratch);
    let opened = vault::open(&path, MASTER).unwrap();

    assert_eq!(opened.file_version(), 2);
    assert_eq!(opened.data.created_at, 1_700_000_000);
    assert_eq!(opened.data.entries.len(), 3);
    let bank = &opened.data.entries[opened.data.position("bank").unwrap()];
    assert_eq!(
        (bank.service.as_str(), bank.password.as_str()),
        ("Bank", "bank-secret-2")
    );
    assert_eq!(bank.created_at, 1_700_000_100);
    assert!(opened
        .data
        .entries
        .iter()
        .all(|e| e.secret_key.is_empty() && e.icon.is_empty()));
    assert!(opened.data.position("CAFÉ-銀行").is_ok());
    assert!(vault::open(&path, "wrong-wrong-wrong").is_err());
}

#[test]
fn opening_alone_changes_nothing_on_disk() {
    let scratch = Scratch::new("mig2-readonly");
    let path = fixture_copy(&scratch);
    vault::open_throttled(&path, MASTER).unwrap();

    assert_eq!(fs::read(&path).unwrap(), FIXTURE);
    assert!(!scratch.path("vault.cmv.v2").exists());
    assert!(!scratch.path("vault.cmv.bak").exists());
}

#[test]
fn a_changed_byte_anywhere_in_a_version_2_file_is_rejected() {
    let scratch = Scratch::new("mig2-bytes");
    let bad = scratch.path("broken.cmv");
    for i in 0..FIXTURE.len() {
        let mut broken = FIXTURE.to_vec();
        broken[i] ^= 0x01;
        fs::write(&bad, &broken).unwrap();
        assert!(vault::open(&bad, MASTER).is_err(), "byte {i} got through");
    }
}

#[test]
fn the_first_save_upgrades_and_keeps_the_original_as_v2() {
    let scratch = Scratch::new("mig2-save");
    let path = fixture_copy(&scratch);
    let mut opened = vault::open(&path, MASTER).unwrap();
    let mut added = entry("whatsapp", "");
    added.set_secret_key("AB12 cd34-EF56");
    opened.data.add(added).unwrap();

    let copy = vault::save(&path, &opened).unwrap();

    assert_eq!(copy, Some(scratch.path("vault.cmv.v2")));
    assert_eq!(version_of(&fs::read(&path).unwrap()), FORMAT_VERSION);
    assert_eq!(fs::read(scratch.path("vault.cmv.v2")).unwrap(), FIXTURE);
    assert_eq!(fs::read(scratch.path("vault.cmv.bak")).unwrap(), FIXTURE);
    assert!(!scratch.path("vault.cmv.v1").exists());

    let upgraded = vault::open(&path, MASTER).unwrap();
    assert_eq!(upgraded.file_version(), FORMAT_VERSION);
    assert_eq!(upgraded.data.entries.len(), 4);
    let key_entry = &upgraded.data.entries[upgraded.data.position("whatsapp").unwrap()];
    assert_eq!(key_entry.secret_key, "AB12cd34EF56");
    // The original still opens, as version 2, without the new entry.
    let original = vault::open(&scratch.path("vault.cmv.v2"), MASTER).unwrap();
    assert_eq!(
        (original.file_version(), original.data.entries.len()),
        (2, 3)
    );
}

#[test]
fn a_current_file_cannot_be_passed_off_as_version_2() {
    let scratch = Scratch::new("mig2-relabel");
    let path = fixture_copy(&scratch);
    let opened = vault::open(&path, MASTER).unwrap();
    vault::save(&path, &opened).unwrap();

    // What a program that only knows version 2 would have to accept: the same bytes, relabelled.
    let mut relabelled = fs::read(&path).unwrap();
    relabelled[8] = 2;
    fs::write(&path, &relabelled).unwrap();
    assert!(vault::open(&path, MASTER).is_err());
    // And a version this program does not know is refused by name.
    relabelled[8] = 5;
    fs::write(&path, &relabelled).unwrap();
    assert!(matches!(
        vault::open(&path, MASTER),
        Err(vault::VaultError::UnsupportedVersion(5))
    ));
}

#[test]
fn later_saves_and_an_existing_v2_copy_are_left_alone() {
    let scratch = Scratch::new("mig2-keep");
    let path = fixture_copy(&scratch);
    fs::write(scratch.path("vault.cmv.v2"), b"older original").unwrap();
    let mut opened = vault::open(&path, MASTER).unwrap();
    vault::save(&path, &opened).unwrap();
    assert_eq!(
        fs::read(scratch.path("vault.cmv.v2")).unwrap(),
        b"older original"
    );

    opened.data.add(entry("second-save", "x")).unwrap();
    assert!(vault::save(&path, &opened).unwrap().is_none());
}

#[test]
fn changing_the_password_of_a_version_2_vault_leaves_the_old_password_in_v2() {
    const NEW: &str = "new-master-67890";
    let scratch = Scratch::new("mig2-passwd");
    let path = fixture_copy(&scratch);
    let mut opened = vault::open(&path, MASTER).unwrap();

    let copy = vault::change_password(&path, NEW, opened.params, &mut opened).unwrap();

    assert_eq!(copy, Some(scratch.path("vault.cmv.v2")));
    for current in [path, scratch.path("vault.cmv.bak")] {
        assert!(vault::open(&current, MASTER).is_err());
        assert_eq!(vault::open(&current, NEW).unwrap().data.entries.len(), 3);
    }
    assert!(vault::open(&scratch.path("vault.cmv.v2"), MASTER).is_ok());
}

#[test]
fn a_backup_made_by_the_version_2_program_can_still_be_restored() {
    let scratch = Scratch::new("mig2-backup");
    // A version 2 backup is the marker followed by a version 2 vault file.
    let mut old_backup = vault::BACKUP_MAGIC.to_vec();
    old_backup.extend_from_slice(FIXTURE);

    let backup = vault::open_backup(&old_backup, MASTER).unwrap();
    assert_eq!(backup.data.entries.len(), 3);
    let path = scratch.path("vault.cmv");
    assert!(vault::restore(&path, &backup).unwrap().is_none());

    assert_eq!(version_of(&fs::read(&path).unwrap()), FORMAT_VERSION);
    assert_eq!(vault::open(&path, MASTER).unwrap().data.entries.len(), 3);
}
