use super::*;

#[test]
fn modul_berukuran_persegi_dan_hanya_nol_satu() {
    let (width, cells) = modules("abc123").unwrap();
    assert_eq!(width, 21); // QR versi 1
    assert_eq!(cells.len(), width * width);
    assert!(cells.chars().all(|c| c == '0' || c == '1'));
    // Pola penentu posisi di pojok kiri atas: baris pertama diawali 7 modul gelap.
    assert!(cells.starts_with("1111111"));
}

#[test]
fn isi_berbeda_menghasilkan_gambar_berbeda() {
    assert_ne!(modules("satu").unwrap().1, modules("dua").unwrap().1);
}

#[test]
fn gambar_terminal_memakai_dua_baris_modul_per_baris_teks() {
    let (width, _) = modules("abc123").unwrap();
    let image = terminal("abc123").unwrap();
    // Zona tenang 4 modul di tiap sisi; dua baris modul per baris teks.
    assert_eq!(image.lines().count(), (width + 8).div_ceil(2));
    assert!(image.contains('\u{2588}'));
}

#[test]
fn teks_terlalu_panjang_ditolak_dengan_pesan() {
    let error = modules(&"x".repeat(4000)).unwrap_err();
    assert!(error.contains("QR"));
    assert!(terminal(&"x".repeat(4000)).is_err());
}
