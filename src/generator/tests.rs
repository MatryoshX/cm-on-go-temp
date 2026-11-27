use super::*;

fn config(length: usize) -> Config {
    Config {
        length,
        lower: true,
        upper: true,
        digits: true,
        symbols: true,
        no_ambiguous: false,
    }
}

#[test]
fn panjang_sesuai_permintaan() {
    for length in [4, 20, 64, MAX_LENGTH] {
        assert_eq!(generate(&config(length)).unwrap().chars().count(), length);
    }
}

#[test]
fn selalu_memuat_tiap_kelompok_aktif() {
    // Panjang 4 = jumlah kelompok, kasus paling ketat.
    for _ in 0..500 {
        let pw = generate(&config(4)).unwrap();
        assert!(pw.chars().any(|c| LOWER.contains(c)));
        assert!(pw.chars().any(|c| UPPER.contains(c)));
        assert!(pw.chars().any(|c| DIGITS.contains(c)));
        assert!(pw.chars().any(|c| SYMBOLS.contains(c)));
    }
}

#[test]
fn tanpa_karakter_mirip() {
    let mut cfg = config(64);
    cfg.no_ambiguous = true;
    for _ in 0..500 {
        let pw = generate(&cfg).unwrap();
        assert!(
            !pw.chars().any(|c| AMBIGUOUS.contains(c)),
            "ditemukan: {}",
            pw.as_str()
        );
    }
}

#[test]
fn tanpa_simbol() {
    let mut cfg = config(64);
    cfg.symbols = false;
    for _ in 0..200 {
        let pw = generate(&cfg).unwrap();
        assert!(!pw.chars().any(|c| SYMBOLS.contains(c)));
    }
}

#[test]
fn semua_jenis_dimatikan_ditolak() {
    let mut cfg = config(20);
    cfg.lower = false;
    cfg.upper = false;
    cfg.digits = false;
    cfg.symbols = false;
    assert!(generate(&cfg).is_err());
}

#[test]
fn panjang_di_luar_batas_ditolak() {
    assert!(generate(&config(3)).is_err()); // kurang dari 4 kelompok
    assert!(generate(&config(MAX_LENGTH + 1)).is_err());
}

#[test]
fn dua_password_berbeda() {
    assert_ne!(
        generate(&config(20)).unwrap(),
        generate(&config(20)).unwrap()
    );
}

#[test]
fn pin_hanya_angka_dan_panjang_sesuai() {
    for _ in 0..200 {
        let pin = generate_pin(6).unwrap();
        assert_eq!(pin.len(), 6);
        assert!(pin.chars().all(|c| c.is_ascii_digit()));
    }
    assert!(generate_pin(3).is_err());
    assert!(generate_pin(33).is_err());
}

#[test]
fn pengelompokan_tampilan() {
    assert_eq!(group("abcdefgh", 4), "abcd efgh");
    assert_eq!(group("abcdefg", 3), "abc def g");
    assert_eq!(group("abcdefg", 0), "abcdefg");
}

#[test]
fn hitung_entropi_dan_label() {
    // PIN 6 digit: 6 x log2(10) = sekitar 19,93 bit.
    assert!((entropy_bits(10, 6) - 19.93).abs() < 0.01);
    assert_eq!(strength_label(19.9), "lemah");
    assert_eq!(strength_label(45.0), "sedang");
    assert_eq!(strength_label(70.0), "kuat");
    assert_eq!(strength_label(120.0), "sangat kuat");
}

#[test]
fn ukuran_kumpulan_karakter() {
    assert_eq!(
        pool_size(&config(20)).unwrap(),
        26 + 26 + 10 + SYMBOLS.len()
    );
    let mut cfg = config(20);
    cfg.no_ambiguous = true;
    // Minus 0, O, 1, l, I.
    assert_eq!(pool_size(&cfg).unwrap(), 26 + 26 + 10 + SYMBOLS.len() - 5);
}
