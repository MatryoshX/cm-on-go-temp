use super::test_support::{scratch_dir, FAST};
use super::*;

const PASSWORD: &str = "uji-coba-tes-12345";

fn sealed() -> Vec<u8> {
    let data = VaultData {
        created_at: 1_700_000_000,
    };
    seal(&data, PASSWORD, FAST).unwrap()
}

#[test]
fn buka_dengan_password_benar() {
    let vault = unseal(&sealed(), PASSWORD).unwrap();
    assert_eq!(vault.data.created_at, 1_700_000_000);
    assert_eq!(vault.params.iterations, 1);
}

#[test]
fn password_salah_ditolak() {
    let hasil = unseal(&sealed(), "uji-coba-tes-12346");
    assert!(matches!(hasil, Err(VaultError::WrongPasswordOrCorrupt)));
}

#[test]
fn mengubah_satu_byte_mana_pun_ditolak() {
    let asli = sealed();
    for i in 0..asli.len() {
        let mut rusak = asli.clone();
        rusak[i] ^= 0x01;
        assert!(unseal(&rusak, PASSWORD).is_err(), "byte ke-{i} lolos");
    }
}

#[test]
fn file_terpotong_atau_ditambah_ditolak() {
    let asli = sealed();
    for panjang in 0..asli.len() {
        assert!(
            unseal(&asli[..panjang], PASSWORD).is_err(),
            "{panjang} byte lolos"
        );
    }
    let mut lebih = asli;
    lebih.push(0);
    assert!(unseal(&lebih, PASSWORD).is_err());
}

#[test]
fn header_yang_diubah_ditolak_walau_masih_valid() {
    // Iterasi 1 -> 2 masih parameter sah, tapi header berbeda dari yang dienkripsi.
    let mut rusak = sealed();
    rusak[14] = 2;
    assert!(matches!(
        unseal(&rusak, PASSWORD),
        Err(VaultError::WrongPasswordOrCorrupt)
    ));
}

#[test]
fn dua_vault_dengan_isi_sama_berbeda_di_disk() {
    assert_ne!(sealed(), sealed());
}

#[test]
fn buat_lalu_buka_dari_file() {
    let dir = scratch_dir("vault");
    let path = dir.join("vault.cmv");

    assert!(matches!(
        open(&path, PASSWORD),
        Err(VaultError::NotFound(_))
    ));
    create(&path, PASSWORD, FAST).unwrap();
    assert!(open(&path, PASSWORD).is_ok());
    assert!(matches!(
        create(&path, PASSWORD, FAST),
        Err(VaultError::AlreadyExists(_))
    ));
    assert!(open(&path, "salah-salah-salah").is_err());

    std::fs::remove_dir_all(&dir).unwrap();
}
