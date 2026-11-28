use super::*;

// Pemisah "/" dikenali Windows dan Linux, jadi tes ini sama di keduanya.
#[test]
fn vault_di_sebelah_folder_bin() {
    assert_eq!(
        vault_path_beside(Path::new("/usb/bin/cm.exe")),
        Path::new("/usb/vault/vault.cmv")
    );
}

#[test]
fn program_di_akar_drive_memakai_folder_program() {
    assert_eq!(
        vault_path_beside(Path::new("/cm.exe")),
        Path::new("/vault/vault.cmv")
    );
}

#[test]
fn vault_bawaan_mutlak_dan_tidak_bergantung_folder_kerja() {
    let path = default_vault_path().unwrap();
    assert!(path.is_absolute());
    assert!(path.ends_with("vault/vault.cmv"));
}
