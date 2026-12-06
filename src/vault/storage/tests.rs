use super::*;
use crate::vault::test_support::scratch_dir;

#[test]
fn first_write_then_overwrite_keeps_a_backup() {
    let dir = scratch_dir("storage");
    let path = dir.join("sub").join("vault.cmv");

    write_atomic(&path, b"one").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"one");
    assert!(!with_suffix(&path, "bak").exists());

    write_atomic(&path, b"two").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"two");
    assert_eq!(fs::read(with_suffix(&path, "bak")).unwrap(), b"one");
    assert!(!with_suffix(&path, "tmp").exists());

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn refreshing_the_backup_makes_it_match_the_current_vault() {
    let dir = scratch_dir("storage-bak");
    let path = dir.join("vault.cmv");

    write_atomic(&path, b"one").unwrap();
    write_atomic(&path, b"two").unwrap();
    assert_eq!(fs::read(with_suffix(&path, "bak")).unwrap(), b"one");

    refresh_backup(&path).unwrap();
    assert_eq!(fs::read(with_suffix(&path, "bak")).unwrap(), b"two");

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn write_once_never_overwrites() {
    let dir = scratch_dir("storage-once");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("vault.cmv.v1");

    assert!(write_once(&path, b"first").unwrap());
    assert!(!write_once(&path, b"second").unwrap());
    assert_eq!(fs::read(&path).unwrap(), b"first");

    fs::remove_dir_all(&dir).unwrap();
}
