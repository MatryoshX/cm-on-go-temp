use super::*;

fn entry(name: &str, username: &str) -> Entry {
    Entry::new(
        name.to_string(),
        username.to_string(),
        Zeroizing::new("rahasia-uji".to_string()),
        "https://contoh.test".to_string(),
        "catatan uji".to_string(),
        100,
    )
}

fn data(entries: Vec<Entry>) -> VaultData {
    VaultData {
        created_at: 1,
        entries,
    }
}

#[test]
fn entri_baru_dibuat_dan_diubah_pada_waktu_yang_sama() {
    let e = entry("bank", "budi");
    assert_eq!((e.created_at, e.updated_at), (100, 100));
    assert_eq!(e.password, "rahasia-uji");
}

#[test]
fn mengganti_password() {
    let mut e = entry("bank", "budi");
    e.set_password(Zeroizing::new("baru-sekali".to_string()));
    assert_eq!(e.password, "baru-sekali");
}

#[test]
fn nama_dicari_tanpa_membedakan_huruf() {
    let d = data(vec![entry("Bank", "a"), entry("Email", "b")]);
    assert_eq!(d.position("eMAIL").unwrap(), 1);
    assert!(matches!(
        d.position("sosmed"),
        Err(VaultError::EntryNotFound(_))
    ));
}

#[test]
fn nama_baru_diperiksa() {
    let d = data(vec![entry("Bank", "a"), entry("Email", "b")]);
    assert!(d.check_name("Sosmed", None).is_ok());
    assert!(matches!(
        d.check_name("", None),
        Err(VaultError::InvalidEntry(_))
    ));
    assert!(matches!(
        d.check_name(&"x".repeat(MAX_NAME_CHARS + 1), None),
        Err(VaultError::InvalidEntry(_))
    ));
    assert!(d.check_name(&"x".repeat(MAX_NAME_CHARS), None).is_ok());
    // Nama yang sudah dipakai ditolak, kecuali oleh entri yang sedang diubah itu sendiri.
    assert!(matches!(
        d.check_name("BANK", None),
        Err(VaultError::EntryExists(_))
    ));
    assert!(d.check_name("BANK", Some(0)).is_ok());
    assert!(d.check_name("BANK", Some(1)).is_err());
}

#[test]
fn pencarian_mencakup_semua_field_kecuali_password() {
    let d = data(vec![entry("Bank", "budi"), entry("Email", "sari")]);
    assert_eq!(d.search("ban").len(), 1); // nama
    assert_eq!(d.search("SARI").len(), 1); // username, huruf besar/kecil diabaikan
    assert_eq!(d.search("contoh.test").len(), 2); // URL
    assert_eq!(d.search("catatan").len(), 2); // catatan
    assert!(d.search("rahasia-uji").is_empty()); // password tidak dicari
}
