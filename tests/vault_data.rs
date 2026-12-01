// Tes integrasi: data yang tidak biasa (password sangat panjang, Unicode) dan vault besar.

mod common;

use cm::vault::{self, Entry};
use common::{entry, Scratch, FAST, MASTER};
use zeroize::Zeroizing;

#[test]
fn password_sangat_panjang_untuk_master_dan_entri() {
    let scratch = Scratch::new("panjang");
    let path = scratch.path("vault.cmv");
    let master = "kata-sandi-panjang-".repeat(5_000); // sekitar 95 ribu karakter
    vault::create(&path, &master, FAST).unwrap();

    let mut opened = vault::open(&path, &master).unwrap();
    let long_secret = "r".repeat(100_000);
    let mut big = entry("besar", &long_secret);
    big.notes = "n".repeat(200_000);
    opened.data.add(big).unwrap();
    vault::save(&path, &master, &opened).unwrap();

    let again = vault::open(&path, &master).unwrap();
    assert_eq!(again.data.entries[0].password, long_secret);
    assert_eq!(again.data.entries[0].notes.len(), 200_000);
    // Beda satu karakter di ujung yang jauh tetap ditolak.
    assert!(vault::open(&path, &master[..master.len() - 1]).is_err());
}

#[test]
fn karakter_unicode_di_master_nama_dan_isi() {
    let scratch = Scratch::new("unicode");
    let path = scratch.path("vault.cmv");
    let master = "kata-sandi-é-銀行-🔑-12";
    vault::create(&path, master, FAST).unwrap();

    let mut opened = vault::open(&path, master).unwrap();
    for name in ["Bañk", "銀行", "🔐 brankas", "école"] {
        opened.data.add(entry(name, "sandi-é-🔑")).unwrap();
    }
    vault::save(&path, master, &opened).unwrap();

    let again = vault::open(&path, master).unwrap();
    assert_eq!(again.data.entries.len(), 4);
    assert_eq!(again.data.entries[2].password, "sandi-é-🔑");
    assert!(again.data.position("ÉCOLE").is_ok()); // huruf besar/kecil Unicode diabaikan
    assert_eq!(again.data.search("銀").len(), 1);
    // Panjang nama dihitung per karakter, bukan per byte.
    assert!(again.data.check_name(&"🔐".repeat(100), None).is_ok());
    assert!(again.data.check_name(&"🔐".repeat(101), None).is_err());
}

#[test]
fn bentuk_unicode_berbeda_dianggap_password_berbeda() {
    // "é" tunggal (U+00E9) dan "e" + aksen (U+0065 U+0301) tampak sama tetapi bukan password
    // yang sama; cm tidak menormalkannya. Dicatat di docs/PANDUAN-HARIAN.md.
    let scratch = Scratch::new("normal");
    let path = scratch.path("vault.cmv");
    vault::create(&path, "kafe-\u{e9}-1234567", FAST).unwrap();
    assert!(vault::open(&path, "kafe-\u{e9}-1234567").is_ok());
    assert!(vault::open(&path, "kafe-e\u{301}-1234567").is_err());
}

fn thousand_entries() -> Vec<Entry> {
    (0..1000)
        .map(|i| {
            Entry::new(
                format!("entri-{i:04}"),
                format!("user{i}"),
                Zeroizing::new(format!("rahasia-{i}")),
                format!("https://situs{i}.contoh.test"),
                String::new(),
                1,
            )
        })
        .collect()
}

#[test]
fn seribu_entri_tersimpan_dicari_diubah_dan_dihapus() {
    let scratch = Scratch::new("seribu");
    let path = scratch.path("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let mut opened = vault::open(&path, MASTER).unwrap();
    for e in thousand_entries() {
        opened.data.add(e).unwrap();
    }
    vault::save(&path, MASTER, &opened).unwrap();

    let mut again = vault::open(&path, MASTER).unwrap();
    assert_eq!(again.data.entries.len(), 1000);
    assert_eq!(again.data.search("").len(), 1000);
    assert_eq!(again.data.search("entri-0999").len(), 1);
    let found = again.data.position("ENTRI-0500").unwrap();
    assert_eq!(again.data.entries[found].password, "rahasia-500");

    again.data.remove("entri-0001").unwrap();
    vault::save(&path, MASTER, &again).unwrap();
    assert_eq!(vault::open(&path, MASTER).unwrap().data.entries.len(), 999);
}

#[test]
fn export_seribu_entri_digabung_ke_vault_lain() {
    let scratch = Scratch::new("seribu-export");
    let source = scratch.path("sumber.cmv");
    let target = scratch.path("tujuan.cmv");
    let export_file = scratch.path("cadangan.cmx");
    vault::create(&source, MASTER, FAST).unwrap();
    let mut opened = vault::open(&source, MASTER).unwrap();
    for e in thousand_entries() {
        opened.data.add(e).unwrap();
    }
    vault::export(&export_file, "export-uji-98765", &opened).unwrap();

    vault::create(&target, MASTER, FAST).unwrap();
    let mut destination = vault::open(&target, MASTER).unwrap();
    let mut imported = vault::open(&export_file, "export-uji-98765").unwrap();
    let report = destination
        .data
        .merge(std::mem::take(&mut imported.data.entries), false);
    assert_eq!((report.added, report.skipped), (1000, 0));

    let again = std::mem::take(&mut opened.data.entries);
    let report = destination.data.merge(again, false);
    assert_eq!((report.added, report.skipped), (0, 1000));
    assert_eq!(destination.data.entries.len(), 1000);
}
