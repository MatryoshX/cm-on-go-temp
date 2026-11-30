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

#[test]
fn pencarian_diurutkan_menurut_nama_dan_kosong_berarti_semua() {
    let d = data(vec![
        entry("zebra", "a"),
        entry("Apel", "b"),
        entry("mangga", "c"),
    ]);
    let names: Vec<&str> = d.search("").iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["Apel", "mangga", "zebra"]);
}

#[test]
fn tambah_menolak_nama_ganda() {
    let mut d = data(vec![entry("Bank", "a")]);
    d.add(entry("Email", "b")).unwrap();
    assert!(matches!(
        d.add(entry("bank", "c")),
        Err(VaultError::EntryExists(_))
    ));
    assert_eq!(d.entries.len(), 2);
}

#[test]
fn ubah_menerapkan_perubahan_dan_waktu() {
    let mut d = data(vec![entry("Bank", "budi")]);
    let changes = Changes {
        rename: Some("  Bank Utama ".to_string()),
        username: Some(String::new()),
        password: Some(Zeroizing::new("baru-sekali".to_string())),
        ..Changes::default()
    };
    let e = d.update("bank", changes, 500).unwrap();
    assert_eq!(e.name, "Bank Utama");
    assert_eq!(e.username, "");
    assert_eq!(e.url, "https://contoh.test"); // tidak disebut = tidak berubah
    assert_eq!(e.password, "baru-sekali");
    assert_eq!((e.created_at, e.updated_at), (100, 500));
}

#[test]
fn ubah_yang_gagal_tidak_mengubah_apa_pun() {
    let mut d = data(vec![entry("Bank", "a"), entry("Email", "b")]);
    let changes = Changes {
        rename: Some("email".to_string()),
        username: Some("lain".to_string()),
        ..Changes::default()
    };
    assert!(matches!(
        d.update("Bank", changes, 500),
        Err(VaultError::EntryExists(_))
    ));
    assert_eq!(
        (d.entries[0].username.as_str(), d.entries[0].updated_at),
        ("a", 100)
    );
    assert!(matches!(
        d.update("sosmed", Changes::default(), 500),
        Err(VaultError::EntryNotFound(_))
    ));
}

#[test]
fn hapus_entri() {
    let mut d = data(vec![entry("Bank", "a"), entry("Email", "b")]);
    assert_eq!(d.remove("BANK").unwrap().name, "Bank");
    assert_eq!(d.entries.len(), 1);
    assert!(d.remove("bank").is_err());
}

#[test]
fn gabung_menambah_yang_baru_dan_melewati_yang_bentrok() {
    let mut d = data(vec![entry("Bank", "lama")]);
    let incoming = vec![entry("bank", "masuk"), entry("Email", "b")];
    let report = d.merge(incoming, false);
    assert_eq!(
        report,
        MergeReport {
            added: 1,
            replaced: 0,
            skipped: 1
        }
    );
    assert_eq!(d.entries.len(), 2);
    assert_eq!(d.entries[0].username, "lama");
}

#[test]
fn gabung_dengan_replace_menggantikan_entri_bentrok() {
    let mut d = data(vec![entry("Bank", "lama")]);
    let report = d.merge(vec![entry("bank", "masuk")], true);
    assert_eq!(
        report,
        MergeReport {
            added: 0,
            replaced: 1,
            skipped: 0
        }
    );
    assert_eq!(d.entries.len(), 1);
    assert_eq!(d.entries[0].username, "masuk");
}
