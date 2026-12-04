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
    let path = default_vault_path().unwrap();
    assert!(path.is_absolute());
    assert!(path.ends_with("vault/vault.cmv"));
}
