// Modul generator: membuat password dan PIN acak.
//
// Konsep Rust yang muncul di sini:
// - `struct` : mengelompokkan beberapa nilai menjadi satu (Config).
// - `Result<T, String>` : hasil yang bisa berhasil (Ok) atau gagal (Err dengan pesan).
// - `#[cfg(test)]` dan `#[test]` : kode tes yang hanya dijalankan oleh `cargo test`.
//
// Catatan keamanan: seluruh angka acak berasal dari `OsRng`, yaitu pembangkit acak
// milik sistem operasi (aman untuk kriptografi). Password dan PIN hasil generate
// dikembalikan sebagai `Zeroizing<String>`, jadi ditimpa nol di memori begitu variabelnya
// dibuang (termasuk saat password dipindahkan ke vault oleh `cm add --generate`).

use rand::rngs::OsRng;
use rand::seq::SliceRandom;
use rand::Rng;
use zeroize::Zeroizing;

const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
// Simbol dipilih yang mudah dicari di keyboard HP.
const SYMBOLS: &str = "!@#$%&*-_=+?.:;,";
// Karakter yang mudah tertukar saat dibaca: nol/O dan satu/l/I.
const AMBIGUOUS: &str = "0O1lI";

const MAX_LENGTH: usize = 256;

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
pub fn generate(cfg: &Config) -> Result<Zeroizing<String>, String> {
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
    let mut chars: Zeroizing<Vec<char>> = Zeroizing::new(Vec::with_capacity(cfg.length));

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

    Ok(Zeroizing::new(chars.iter().collect()))
}

/// Membuat PIN yang hanya berisi angka.
pub fn generate_pin(length: usize) -> Result<Zeroizing<String>, String> {
    if !(4..=32).contains(&length) {
        return Err("panjang PIN harus 4 sampai 32 digit".to_string());
    }
    let mut rng = OsRng;
    Ok(Zeroizing::new(
        (0..length)
            .map(|_| char::from(b'0' + rng.gen_range(0..10u8)))
            .collect(),
    ))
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
mod tests;
