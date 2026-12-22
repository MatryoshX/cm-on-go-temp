// Integration tests: vault files that are corrupt, truncated, or left behind by an interrupted
// write, and how to recover them (see docs/BACKUP-PEMULIHAN.md).

mod common;

use cm::vault::{self, VaultError};
use common::{entry, Scratch, FAST, MASTER};
use std::fs;
use std::path::PathBuf;

/// A vault with 20 entries. `.bak` holds the empty vault (one save older).
fn vault_with_entries(scratch: &Scratch) -> PathBuf {
    let path = scratch.path("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let mut opened = vault::open(&path, MASTER).unwrap();
    for i in 0..20 {
        opened
            .data
            .add(entry(&format!("entry-{i}"), "secret"))
            .unwrap();
    }
    vault::save(&path, &opened).unwrap();
    path
}

#[test]
fn a_changed_byte_anywhere_is_rejected() {
    let scratch = Scratch::new("byte");
    let original = fs::read(vault_with_entries(&scratch)).unwrap();
    let bad = scratch.path("broken.cmv");
    let last = original.len() - 1;
    for i in (0..original.len()).step_by(5).chain([last]) {
        let mut broken = original.clone();
        broken[i] ^= 0x01;
        fs::write(&bad, &broken).unwrap();
        assert!(vault::open(&bad, MASTER).is_err(), "byte {i} got through");
    }
}

#[test]
fn truncated_empty_or_non_vault_files_are_rejected() {
    let scratch = Scratch::new("truncate");
    let original = fs::read(vault_with_entries(&scratch)).unwrap();
    let bad = scratch.path("broken.cmv");
    for len in [
        0,
        1,
        8,
        61,
        62,
        77,
        78,
        133,
        134,
        149,
        150,
        original.len() / 2,
        original.len() - 1,
    ] {
        fs::write(&bad, &original[..len]).unwrap();
        assert!(
            vault::open(&bad, MASTER).is_err(),
            "{len} bytes got through"
        );
    }
    // Below the minimum length the message is "truncated"/"not a vault", not "wrong password".
    fs::write(&bad, &original[..40]).unwrap();
    assert!(matches!(
        vault::open(&bad, MASTER),
        Err(VaultError::InvalidFormat(_))
    ));
    fs::write(&bad, vec![0xAB; original.len()]).unwrap();
    assert!(matches!(
        vault::open(&bad, MASTER),
        Err(VaultError::InvalidFormat(_))
    ));
    let mut extra = original;
    extra.push(0);
    fs::write(&bad, &extra).unwrap();
    assert!(vault::open(&bad, MASTER).is_err());
}

#[test]
fn leftover_tmp_from_an_interrupted_write_does_no_harm() {
    let scratch = Scratch::new("tmp");
    let path = vault_with_entries(&scratch);
    // Imitates a process that died while writing `.tmp`, before the rename.
    let tmp = scratch.path("vault.cmv.tmp");
    let half = fs::read(&path).unwrap();
    fs::write(&tmp, &half[..half.len() / 2]).unwrap();

    let mut opened = vault::open(&path, MASTER).unwrap();
    assert_eq!(opened.data.entries.len(), 20);

    opened.data.add(entry("new", "x")).unwrap();
    vault::save(&path, &opened).unwrap();
    assert!(!tmp.exists());
    assert_eq!(vault::open(&path, MASTER).unwrap().data.entries.len(), 21);
}

#[test]
fn truncated_vault_is_recovered_from_the_bak_one_save_older() {
    let scratch = Scratch::new("recover");
    let path = vault_with_entries(&scratch);
    let mut opened = vault::open(&path, MASTER).unwrap();
    opened.data.add(entry("latest", "x")).unwrap();
    vault::save(&path, &opened).unwrap(); // `.bak` = 20 entries, vault = 21

    let size = fs::metadata(&path).unwrap().len();
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(size / 2)
        .unwrap();
    assert!(vault::open(&path, MASTER).is_err());

    fs::copy(scratch.path("vault.cmv.bak"), &path).unwrap();
    let restored = vault::open(&path, MASTER).unwrap();
    assert_eq!(restored.data.entries.len(), 20);
    assert!(restored.data.position("latest").is_err());
}

#[test]
fn bak_and_old_copies_after_changing_the_master_password() {
    const NEW: &str = "new-master-67890";
    let scratch = Scratch::new("passwd");
    let path = vault_with_entries(&scratch);
    let old_copy = scratch.path("old-copy.cmv");
    fs::copy(&path, &old_copy).unwrap();

    let mut opened = vault::open(&path, MASTER).unwrap();
    vault::change_password(&path, NEW, opened.params, &mut opened).unwrap();

    // `.bak` uses the new password too; a copy made before `passwd` keeps the old one.
    let bak = scratch.path("vault.cmv.bak");
    assert!(vault::open(&bak, MASTER).is_err());
    assert_eq!(vault::open(&bak, NEW).unwrap().data.entries.len(), 20);
    assert_eq!(
        vault::open(&old_copy, MASTER).unwrap().data.entries.len(),
        20
    );
    assert!(vault::open(&old_copy, NEW).is_err());
}

#[test]
fn delay_from_a_corrupt_file_persists_after_recovery_until_fail_is_deleted() {
    let scratch = Scratch::new("delay");
    let path = vault_with_entries(&scratch);
    let good = fs::read(&path).unwrap();
    fs::write(&path, &good[..good.len() / 2]).unwrap();
    for _ in 0..3 {
        assert!(matches!(
            vault::open_throttled(&path, MASTER),
            Err(VaultError::WrongPasswordOrCorrupt)
        ));
    }

    // The vault is restored, but the failure record (`.fail`) is still there: even the right
    // password has to wait.
    fs::write(&path, &good).unwrap();
    assert!(matches!(
        vault::open_throttled(&path, MASTER),
        Err(VaultError::TooManyAttempts(_))
    ));
    fs::remove_file(scratch.path("vault.cmv.fail")).unwrap();
    assert!(vault::open_throttled(&path, MASTER).is_ok());
}
