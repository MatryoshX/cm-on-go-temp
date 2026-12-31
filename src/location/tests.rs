use super::*;

// The "/" separator is understood by Windows and Linux, so this test is the same on both.
#[test]
fn vault_is_next_to_bin_folder() {
    assert_eq!(
        vault_path_beside(Path::new("/usb/bin/cm.exe")),
        Path::new("/usb/vault/vault.cmv")
    );
}

#[test]
fn program_at_drive_root_uses_program_folder() {
    assert_eq!(
        vault_path_beside(Path::new("/cm.exe")),
        Path::new("/vault/vault.cmv")
    );
}

#[test]
fn default_vault_is_absolute_and_ignores_working_folder() {
    let path = default_location().unwrap().vault;
    assert!(path.is_absolute());
    assert!(path.ends_with("vault/vault.cmv"));
}

#[test]
fn only_a_folder_named_bin_is_left_for_its_parent() {
    let beside = |exe| vault_path_beside(Path::new(exe));
    assert_eq!(beside("/usb/Bin/cm.exe"), Path::new("/usb/vault/vault.cmv"));
    assert_eq!(
        beside("/home/Downloads/cm.exe"),
        Path::new("/home/Downloads/vault/vault.cmv")
    );
}

#[test]
fn a_vault_at_the_old_place_is_reported() {
    let root = std::env::temp_dir().join(format!("cm-location-{}", std::process::id()));
    let exe = root.join("tools").join("cm.exe");
    let old = root.join("vault").join("vault.cmv");
    let new = root.join("tools").join("vault").join("vault.cmv");
    assert!(locate(&exe).old.is_none());

    std::fs::create_dir_all(old.parent().unwrap()).unwrap();
    std::fs::write(&old, b"x").unwrap();
    assert_eq!(locate(&exe).only_old(), Some(old.as_path()));
    // In `bin` the old place and the new one are the same.
    assert!(locate(&root.join("bin").join("cm.exe")).old.is_none());

    std::fs::create_dir_all(new.parent().unwrap()).unwrap();
    std::fs::write(&new, b"x").unwrap();
    let both = locate(&exe);
    assert_eq!(both.old, Some(old));
    assert!(both.only_old().is_none());
    std::fs::remove_dir_all(&root).unwrap();
}
