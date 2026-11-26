// Modul generator: membuat password dan PIN acak.
//
// Konsep Rust yang muncul di sini:
// - `struct` : mengelompokkan beberapa nilai menjadi satu (Config).
// - `Result<T, String>` : hasil yang bisa berhasil (Ok) atau gagal (Err dengan pesan).
// - `#[cfg(test)]` dan `#[test]` : kode tes yang hanya dijalankan oleh `cargo test`.
//
// Catatan keamanan: seluruh angka acak berasal dari `OsRng`, yaitu pembangkit acak
// milik sistem operasi (aman untuk kriptografi). Penghapusan password dari memori
// (`zeroize`) baru ditambahkan di CP2.

use rand::rngs::OsRng;
use rand::seq::SliceRandom;
use rand::Rng;

const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
// Simbol dipilih yang mudah dicari di keyboard HP.
const SYMBOLS: &str = "!@#$%&*-_=+?.:;,";
// Karakter yang mudah tertukar saat dibaca: nol/O dan satu/l/I.
const AMBIGUOUS: &str = "0O1lI";

pub const MAX_LENGTH: usize = 256;

/// Pengaturan untuk membuat satu password.
pub struct Config {
    pub length: usize,
    pub lower: bool,
    pub upper: bool,
    pub digits: bool,
    pub symbols: bool,
    pub no_ambiguous: bool,
}

/// Daftar kelompok karakter yang aktif, sudah dibersihkan dari karakter mirip bila diminta.
fn active_classes(cfg: &Config) -> Result<Vec<Vec<char>>, String> {
    let mut classes = Vec::new();
    for (aktif, set) in [
        (cfg.lower, LOWER),
        (cfg.upper, UPPER),
        (cfg.digits, DIGITS),
        (cfg.symbols, SYMBOLS),
    ] {
        if !aktif {
            continue;
        }
        let chars: Vec<char> = set
            .chars()
            .filter(|c| !(cfg.no_ambiguous && AMBIGUOUS.contains(*c)))
            .collect();
        classes.push(chars);
    }
    if classes.is_empty() {
        return Err("minimal satu jenis karakter harus aktif".to_string());
    }
    Ok(classes)
}

/// Jumlah karakter berbeda yang mungkin muncul (dipakai untuk menghitung kekuatan).
pub fn pool_size(cfg: &Config) -> Result<usize, String> {
    Ok(active_classes(cfg)?.iter().map(|c| c.len()).sum())
}

/// Membuat satu password. Dijamin memuat minimal satu karakter dari tiap kelompok aktif.
pub fn generate(cfg: &Config) -> Result<String, String> {
    let classes = active_classes(cfg)?;
    if cfg.length > MAX_LENGTH {
        return Err(format!("panjang maksimal {MAX_LENGTH} karakter"));
    }
    if cfg.length < classes.len() {
        return Err(format!(
            "panjang minimal {} untuk jenis karakter yang aktif",
            classes.len()
        ));
    }

    let mut rng = OsRng;
    let mut chars: Vec<char> = Vec::with_capacity(cfg.length);

    // 1) Satu karakter dari tiap kelompok, supaya syarat "minimal satu" terpenuhi.
    for class in &classes {
        chars.push(class[rng.gen_range(0..class.len())]);
    }
    // 2) Sisanya dipilih dari gabungan semua kelompok.
    let pool: Vec<char> = classes.concat();
    while chars.len() < cfg.length {
        chars.push(pool[rng.gen_range(0..pool.len())]);
    }
    // 3) Acak urutan, supaya karakter wajib tadi tidak selalu berada di depan.
    chars.shuffle(&mut rng);

    Ok(chars.into_iter().collect())
}

/// Membuat PIN yang hanya berisi angka.
pub fn generate_pin(length: usize) -> Result<String, String> {
    if !(4..=32).contains(&length) {
        return Err("panjang PIN harus 4 sampai 32 digit".to_string());
    }
    let mut rng = OsRng;
    Ok((0..length)
        .map(|_| char::from(b'0' + rng.gen_range(0..10u8)))
        .collect())
}

/// Perkiraan kekuatan dalam bit: panjang x log2(jumlah karakter yang mungkin).
/// Angka ini sedikit di atas nilai sebenarnya karena aturan "minimal satu per kelompok".
pub fn entropy_bits(pool_size: usize, length: usize) -> f64 {
    length as f64 * (pool_size as f64).log2()
}

pub fn strength_label(bits: f64) -> &'static str {
    match bits {
        b if b < 40.0 => "lemah",
        b if b < 60.0 => "sedang",
        b if b < 80.0 => "kuat",
        _ => "sangat kuat",
    }
}

/// Memecah teks per `size` karakter, dipisah spasi (hanya untuk tampilan).
pub fn group(text: &str, size: usize) -> String {
    if size == 0 {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    chars
        .chunks(size)
        .map(|part| part.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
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
                "ditemukan: {pw}"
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
}
