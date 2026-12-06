// Integration tests: opening and upgrading a version 1 vault. The fixture is a real version 1
// file (made independently of the Rust code) with test data only: master password MASTER,
// entries "bank", "email", and "café-銀行".

mod common;

use cm::vault::{self, FORMAT_VERSION};
use common::{entry, Scratch, MASTER};
use std::fs;
use std::path::PathBuf;

const FIXTURE: &[u8] = include_bytes!("fixtures/v1-vault.cmv");

/// Version number stored in a vault file (bytes 8 and 9, little-endian).
fn version_of(file: &[u8]) -> u16 {
    u16::from_le_bytes([file[8], file[9]])
}

/// A copy of the fixture in a scratch folder.
fn fixture_copy(scratch: &Scratch) -> PathBuf {
    let path = scratch.path("vault.cmv");
    fs::write(&path, FIXTURE).unwrap();
    path
}

#[test]
fn the_fixture_is_really_version_1() {
    assert_eq!(version_of(FIXTURE), 1);
}

#[test]
fn a_version_1_vault_opens_with_all_its_entries() {
    let scratch = Scratch::new("mig-open");
    let path = fixture_copy(&scratch);
    let opened = vault::open(&path, MASTER).unwrap();

    assert_eq!(opened.file_version(), 1);
    assert_eq!(opened.data.created_at, 1_700_000_000);
    assert_eq!(opened.data.entries.len(), 3);
    let bank = &opened.data.entries[opened.data.position("BANK").unwrap()];
    assert_eq!(
        (bank.username.as_str(), bank.password.as_str()),
        ("budi", "bank-secret-1")
    );
    assert_eq!(bank.url, "https://bank.example.test");
    let email = &opened.data.entries[opened.data.position("email").unwrap()];
    assert_eq!(
        (email.created_at, email.updated_at),
        (1_700_000_200, 1_700_000_300)
    );
    assert!(opened.data.position("CAFÉ-銀行").is_ok());
    assert!(vault::open(&path, "wrong-wrong-wrong").is_err());
}

#[test]
fn opening_alone_changes_nothing_on_disk() {
    let scratch = Scratch::new("mig-readonly");
    let path = fixture_copy(&scratch);
    vault::open(&path, MASTER).unwrap();
    vault::open_throttled(&path, MASTER).unwrap();

    assert_eq!(fs::read(&path).unwrap(), FIXTURE);
    assert!(!scratch.path("vault.cmv.v1").exists());
    assert!(!scratch.path("vault.cmv.bak").exists());
}

#[test]
fn a_changed_byte_anywhere_in_a_version_1_file_is_rejected() {
    let scratch = Scratch::new("mig-bytes");
    let bad = scratch.path("broken.cmv");
    for i in 0..FIXTURE.len() {
        let mut broken = FIXTURE.to_vec();
        broken[i] ^= 0x01;
        fs::write(&bad, &broken).unwrap();
        assert!(vault::open(&bad, MASTER).is_err(), "byte {i} got through");
    }
}

#[test]
fn the_first_save_upgrades_to_version_2_and_keeps_the_original() {
    let scratch = Scratch::new("mig-save");
    let path = fixture_copy(&scratch);
    let mut opened = vault::open(&path, MASTER).unwrap();
    opened.data.add(entry("added-later", "x")).unwrap();

    let copy = vault::save(&path, &opened).unwrap();

    assert_eq!(copy, Some(scratch.path("vault.cmv.v1")));
    let saved = fs::read(&path).unwrap();
    assert_eq!(version_of(&saved), FORMAT_VERSION);
    // `.v1` is the untouched original; `.bak` is the version replaced by this save (also v1).
    assert_eq!(fs::read(scratch.path("vault.cmv.v1")).unwrap(), FIXTURE);
    assert_eq!(fs::read(scratch.path("vault.cmv.bak")).unwrap(), FIXTURE);

    let upgraded = vault::open(&path, MASTER).unwrap();
    assert_eq!(upgraded.file_version(), FORMAT_VERSION);
    assert_eq!(upgraded.data.entries.len(), 4);
    assert_eq!(upgraded.params.memory_kib, opened.params.memory_kib);
    assert_eq!(upgraded.params.iterations, opened.params.iterations);
    // The original still opens as version 1.
    let original = vault::open(&scratch.path("vault.cmv.v1"), MASTER).unwrap();
    assert_eq!(original.data.entries.len(), 3);
}

#[test]
fn later_saves_do_not_touch_the_v1_copy_or_report_an_upgrade() {
    let scratch = Scratch::new("mig-later");
    let path = fixture_copy(&scratch);
    let mut opened = vault::open(&path, MASTER).unwrap();
    vault::save(&path, &opened).unwrap();

    let v1_copy = scratch.path("vault.cmv.v1");
    fs::write(&v1_copy, b"marker").unwrap();
    opened.data.add(entry("second-save", "x")).unwrap();
    assert!(vault::save(&path, &opened).unwrap().is_none());
    assert_eq!(fs::read(&v1_copy).unwrap(), b"marker");

    let mut again = vault::open(&path, MASTER).unwrap();
    again.data.remove("bank").unwrap();
    assert!(vault::save(&path, &again).unwrap().is_none());
}

#[test]
fn an_existing_v1_copy_is_never_overwritten() {
    let scratch = Scratch::new("mig-keep");
    let path = fixture_copy(&scratch);
    fs::write(scratch.path("vault.cmv.v1"), b"older original").unwrap();

    let opened = vault::open(&path, MASTER).unwrap();
    vault::save(&path, &opened).unwrap();

    assert_eq!(
        fs::read(scratch.path("vault.cmv.v1")).unwrap(),
        b"older original"
    );
    assert_eq!(version_of(&fs::read(&path).unwrap()), FORMAT_VERSION);
}

#[test]
fn changing_the_password_of_a_version_1_vault_upgrades_it_and_leaves_the_old_password_in_v1() {
    const NEW: &str = "new-master-67890";
    let scratch = Scratch::new("mig-passwd");
    let path = fixture_copy(&scratch);
    let mut opened = vault::open(&path, MASTER).unwrap();

    let copy = vault::change_password(&path, NEW, &mut opened).unwrap();

    assert_eq!(copy, Some(scratch.path("vault.cmv.v1")));
    for current in [path, scratch.path("vault.cmv.bak")] {
        assert!(vault::open(&current, MASTER).is_err());
        assert_eq!(vault::open(&current, NEW).unwrap().data.entries.len(), 3);
    }
    // The upgrade copy is the old file: it keeps the old password.
    assert!(vault::open(&scratch.path("vault.cmv.v1"), MASTER).is_ok());
    assert!(vault::open(&scratch.path("vault.cmv.v1"), NEW).is_err());
}

#[test]
fn an_export_of_a_version_1_vault_is_a_version_2_file() {
    let scratch = Scratch::new("mig-export");
    let path = fixture_copy(&scratch);
    let opened = vault::open(&path, MASTER).unwrap();
    let export_file = scratch.path("backup.cmx");

    vault::export(&export_file, "export-test-98765", &opened).unwrap();

    assert_eq!(version_of(&fs::read(&export_file).unwrap()), FORMAT_VERSION);
    let copy = vault::open(&export_file, "export-test-98765").unwrap();
    assert_eq!(copy.data.entries.len(), 3);
    // Exporting never replaces the vault file itself.
    assert_eq!(fs::read(&path).unwrap(), FIXTURE);
}
