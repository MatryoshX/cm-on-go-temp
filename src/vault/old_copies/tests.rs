use super::*;
use crate::vault::test_support::scratch_dir;
use std::fs;

#[test]
fn only_the_copies_of_this_vault_are_listed() {
    let dir = scratch_dir("old-copies-list");
    fs::create_dir_all(&dir).unwrap();
    let vault = dir.join("vault.cmv");
    for name in [
        "vault.cmv",
        "vault.cmv.bak",
        "vault.cmv.lock",
        "vault.cmv.v3",
        "vault.cmv.before-restore-1766400000",
        "vault.cmv.vx",
        "vault.cmv.v",
        "vault.cmv.before-restore-old",
        "other.cmv.v3",
        "cm-backup-2026-12-22.cmb",
    ] {
        fs::write(dir.join(name), b"x").unwrap();
    }
    fs::create_dir(dir.join("vault.cmv.v2")).unwrap();

    assert_eq!(
        old_copies(&vault).unwrap(),
        [
            dir.join("vault.cmv.before-restore-1766400000"),
            dir.join("vault.cmv.v3"),
        ]
    );
}

#[test]
fn deleting_removes_the_copies_and_nothing_else() {
    let dir = scratch_dir("old-copies-delete");
    fs::create_dir_all(&dir).unwrap();
    let vault = dir.join("vault.cmv");
    for name in ["vault.cmv", "vault.cmv.bak", "vault.cmv.v1", "vault.cmv.v2"] {
        fs::write(dir.join(name), b"x").unwrap();
    }

    assert_eq!(delete_old_copies(&vault).unwrap(), 2);
    assert!(old_copies(&vault).unwrap().is_empty());
    assert!(vault.exists() && dir.join("vault.cmv.bak").exists());
    assert_eq!(delete_old_copies(&vault).unwrap(), 0);
}
