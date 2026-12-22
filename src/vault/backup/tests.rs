use super::*;
use crate::vault::test_support::{scratch_dir, FAST};
use crate::vault::{create, open, save, Entry};
use std::path::PathBuf;
use zeroize::Zeroizing;

const MASTER: &str = "test-master-12345";

fn entry(name: &str, password: &str) -> Entry {
    Entry::new(
        name.to_string(),
        "",
        "budi".to_string(),
        Zeroizing::new(password.to_string()),
        String::new(),
        String::new(),
        1,
    )
}

/// A vault file holding one entry, in a fresh test folder.
fn vault_with_entry(name: &str) -> (PathBuf, PathBuf, Vault) {
    let dir = scratch_dir(name);
    let path = dir.join("vault.cmv");
    create(&path, MASTER, FAST).unwrap();
    let mut vault = open(&path, MASTER).unwrap();
    vault.data.add(entry("bank", "test-secret")).unwrap();
    save(&path, &vault).unwrap();
    (dir, path, vault)
}

#[test]
fn a_backup_opens_with_the_master_password_and_holds_the_entries() {
    let (dir, _, vault) = vault_with_entry("backup-open");
    let bytes = backup(&vault).unwrap();

    assert!(bytes.starts_with(BACKUP_MAGIC));
    assert!(open_backup(&bytes, "wrong-on-purpose-123").is_err());
    let copy = open_backup(&bytes, MASTER).unwrap();
    assert_eq!(copy.data.entries.len(), 1);
    assert_eq!(copy.data.entries[0].password, "test-secret");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn files_without_the_marker_are_not_backups() {
    let (dir, path, _) = vault_with_entry("backup-marker");
    // A plain copy of the vault file is a valid vault, but not a backup made by cm.
    let plain = std::fs::read(&path).unwrap();
    assert!(matches!(
        open_backup(&plain, MASTER),
        Err(VaultError::NotABackup)
    ));
    assert!(matches!(
        open_backup(b"", MASTER),
        Err(VaultError::NotABackup)
    ));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn changing_any_single_byte_of_a_backup_is_rejected() {
    let (dir, _, vault) = vault_with_entry("backup-tamper");
    let original = backup(&vault).unwrap();
    for i in 0..original.len() {
        let mut broken = original.clone();
        broken[i] ^= 1;
        assert!(open_backup(&broken, MASTER).is_err(), "byte {i}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn backup_to_file_does_not_overwrite() {
    let (dir, _, vault) = vault_with_entry("backup-file");
    let file = dir.join("copy.cmb");

    backup_to_file(&file, &vault).unwrap();
    let bytes = std::fs::read(&file).unwrap();
    assert_eq!(open_backup(&bytes, MASTER).unwrap().data.entries.len(), 1);

    assert!(matches!(
        backup_to_file(&file, &vault),
        Err(VaultError::AlreadyExists(_))
    ));
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn restore_replaces_the_vault_and_keeps_the_old_one() {
    const NEW_MASTER: &str = "another-master-9876";
    let (dir, path, vault) = vault_with_entry("backup-restore");
    let bytes = backup(&vault).unwrap();

    // The vault changes after the backup: a new entry and a new master password.
    let mut changed = open(&path, MASTER).unwrap();
    changed.data.add(entry("email", "other-secret")).unwrap();
    crate::vault::change_password(&path, NEW_MASTER, changed.params, &mut changed).unwrap();
    let before = std::fs::read(&path).unwrap();

    let restored = open_backup(&bytes, MASTER).unwrap();
    let kept = restore(&path, &restored).unwrap().unwrap();

    // The vault is back to the backup: one entry, the old master password.
    assert!(open(&path, NEW_MASTER).is_err());
    assert_eq!(open(&path, MASTER).unwrap().data.entries.len(), 1);
    // What was replaced is kept byte for byte, and still opens with its own password.
    assert_eq!(std::fs::read(&kept).unwrap(), before);
    assert_eq!(open(&kept, NEW_MASTER).unwrap().data.entries.len(), 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn restore_creates_the_vault_when_there_is_none() {
    let (dir, path, vault) = vault_with_entry("backup-restore-new");
    let bytes = backup(&vault).unwrap();
    std::fs::remove_file(&path).unwrap();

    let restored = open_backup(&bytes, MASTER).unwrap();
    assert_eq!(restore(&path, &restored).unwrap(), None);
    assert_eq!(open(&path, MASTER).unwrap().data.entries.len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}
