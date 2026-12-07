use super::*;
use crate::vault::test_support::scratch_dir;

#[test]
fn a_second_holder_is_refused_until_the_first_lets_go() {
    let dir = scratch_dir("lock-second");
    let vault = dir.join("vault.cmv");

    let first = InstanceLock::acquire(&vault).unwrap();
    let message = InstanceLock::acquire(&vault).err().unwrap();
    assert!(message.contains("already open"), "{message}");

    drop(first);
    assert!(InstanceLock::acquire(&vault).is_ok());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_lock_file_is_next_to_the_vault_and_removed_on_release() {
    let dir = scratch_dir("lock-file");
    let vault = dir.join("vault.cmv");

    let lock = InstanceLock::acquire(&vault).unwrap();
    assert!(dir.join("vault.cmv.lock").exists());
    assert!(!vault.exists());
    drop(lock);
    assert!(!dir.join("vault.cmv.lock").exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_vault_folder_is_created_when_missing() {
    let dir = scratch_dir("lock-folder");
    let vault = dir.join("not").join("yet").join("vault.cmv");
    let lock = InstanceLock::acquire(&vault).unwrap();
    assert!(vault.parent().unwrap().is_dir());
    // Windows refuses to remove a folder that holds a file that is still open.
    drop(lock);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn different_vaults_do_not_block_each_other() {
    let dir = scratch_dir("lock-two-vaults");
    let one = InstanceLock::acquire(&dir.join("one.cmv")).unwrap();
    let two = InstanceLock::acquire(&dir.join("two.cmv"));
    assert!(two.is_ok());
    drop((one, two));
    fs::remove_dir_all(&dir).unwrap();
}
