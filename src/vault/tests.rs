use super::test_support::{scratch_dir, FAST};
use super::*;

const PASSWORD: &str = "uji-coba-tes-12345";

fn sealed() -> Vec<u8> {
    let data = VaultData {
        created_at: 1_700_000_000,
        entries: Vec::new(),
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

fn sample_entry() -> Entry {
    Entry::new(
        "bank".to_string(),
        "budi".to_string(),
        Zeroizing::new("rahasia-uji".to_string()),
        String::new(),
        String::new(),
        1_700_000_100,
    )
}

#[test]
fn entri_tersimpan_dan_terbaca_kembali() {
    let data = VaultData {
        created_at: 1,
        entries: vec![sample_entry()],
    };
    let vault = unseal(&seal(&data, PASSWORD, FAST).unwrap(), PASSWORD).unwrap();
    let entry = &vault.data.entries[0];
    assert_eq!(entry.name, "bank");
    assert_eq!(entry.password, "rahasia-uji");
    assert_eq!(entry.updated_at, 1_700_000_100);
}

#[test]
fn isi_vault_cp2_tanpa_daftar_entri_tetap_terbaca() {
    // Persis bentuk JSON yang ditulis CP2: hanya `created_at`.
    let data: VaultData = serde_json::from_str(r#"{"created_at":1700000000}"#).unwrap();
    assert_eq!(data.created_at, 1_700_000_000);
    assert!(data.entries.is_empty());
}

#[test]
fn simpan_menulis_perubahan_dan_menyisakan_versi_lama_di_bak() {
    let dir = scratch_dir("vault-save");
    let path = dir.join("vault.cmv");
    let bak = dir.join("vault.cmv.bak");

    create(&path, PASSWORD, FAST).unwrap();
    let mut vault = open(&path, PASSWORD).unwrap();
    vault.data.entries.push(sample_entry());
    save(&path, PASSWORD, &vault).unwrap();

    assert_eq!(open(&path, PASSWORD).unwrap().data.entries.len(), 1);
    assert!(open(&bak, PASSWORD).unwrap().data.entries.is_empty());

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn ganti_password_mematikan_password_lama_di_vault_dan_bak() {
    const BARU: &str = "password-baru-9876";
    let dir = scratch_dir("vault-passwd");
    let path = dir.join("vault.cmv");
    let bak = dir.join("vault.cmv.bak");

    create(&path, PASSWORD, FAST).unwrap();
    let mut vault = open(&path, PASSWORD).unwrap();
    vault.data.entries.push(sample_entry());
    save(&path, PASSWORD, &vault).unwrap(); // sekarang .bak ada dan memakai password lama
    change_password(&path, BARU, &vault).unwrap();

    for file in [&path, &bak] {
        assert!(open(file, PASSWORD).is_err());
        assert_eq!(open(file, BARU).unwrap().data.entries.len(), 1);
    }

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn export_dibuka_dengan_password_export_dan_tidak_menimpa() {
    const EXPORT: &str = "password-export-4321";
    let dir = scratch_dir("vault-export");
    let path = dir.join("vault.cmv");
    let file = dir.join("salinan.cmx");

    create(&path, PASSWORD, FAST).unwrap();
    let mut vault = open(&path, PASSWORD).unwrap();
    vault.data.entries.push(sample_entry());
    export(&file, EXPORT, &vault).unwrap();

    // Password export berbeda dari master; master password tidak membuka file export.
    assert!(open(&file, PASSWORD).is_err());
    let copy = open(&file, EXPORT).unwrap();
    assert_eq!(copy.data.entries.len(), 1);
    assert_eq!(copy.data.entries[0].password, "rahasia-uji");
    assert_eq!(copy.params.iterations, vault.params.iterations);

    // Tidak menimpa, dan tidak meninggalkan file sementara atau .bak.
    assert!(matches!(
        export(&file, EXPORT, &vault),
        Err(VaultError::AlreadyExists(_))
    ));
    assert!(!dir.join("salinan.cmx.tmp").exists() && !dir.join("salinan.cmx.bak").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn password_salah_berulang_memicu_jeda_dan_berhasil_mereset() {
    let dir = scratch_dir("vault-throttle");
    let path = dir.join("vault.cmv");
    create(&path, PASSWORD, FAST).unwrap();

    for _ in 0..2 {
        assert!(matches!(
            open_throttled(&path, "salah-salah-salah"),
            Err(VaultError::WrongPasswordOrCorrupt)
        ));
    }
    // Berhasil di sela-sela mereset hitungan.
    assert!(open_throttled(&path, PASSWORD).is_ok());
    for _ in 0..3 {
        let _ = open_throttled(&path, "salah-salah-salah");
    }
    // Setelah tiga kali salah berturut-turut, password yang benar pun ditolak selama jeda.
    assert!(matches!(
        open_throttled(&path, PASSWORD),
        Err(VaultError::TooManyAttempts(_))
    ));
    assert!(check_delay(&path).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}
