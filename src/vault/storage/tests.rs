use super::*;
use crate::vault::test_support::scratch_dir;

#[test]
fn tulis_pertama_lalu_timpa_dengan_cadangan() {
    let dir = scratch_dir("storage");
    let path = dir.join("sub").join("vault.cmv");

    write_atomic(&path, b"satu").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"satu");
    assert!(!with_suffix(&path, "bak").exists());

    write_atomic(&path, b"dua").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"dua");
    assert_eq!(fs::read(with_suffix(&path, "bak")).unwrap(), b"satu");
    assert!(!with_suffix(&path, "tmp").exists());

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn perbarui_cadangan_menyamakannya_dengan_vault_sekarang() {
    let dir = scratch_dir("storage-bak");
    let path = dir.join("vault.cmv");

    write_atomic(&path, b"satu").unwrap();
    write_atomic(&path, b"dua").unwrap();
    assert_eq!(fs::read(with_suffix(&path, "bak")).unwrap(), b"satu");

    refresh_backup(&path).unwrap();
    assert_eq!(fs::read(with_suffix(&path, "bak")).unwrap(), b"dua");

    fs::remove_dir_all(&dir).unwrap();
}
