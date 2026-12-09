// The generator module: creates random passwords and PINs.
//
// Besides Latin characters, a password can use hiragana, katakana, and the jōyō kanji (CP12).
//
// Rust concepts that appear here:
// - `struct` : groups several values into one (Config).
// - `Result<T, String>` : an outcome that can succeed (Ok) or fail (Err with a message).
// - `#[cfg(test)]` and `#[test]` : test code that only `cargo test` runs.
//
// Security note: all random numbers come from `OsRng`, the operating system's random generator
// (safe for cryptography). Generated passwords and PINs are returned as `Zeroizing<String>`, so
// they are overwritten with zeros in memory as soon as the variable is dropped (including when
// the password is moved into the vault by `cm add --generate`).

use rand::rngs::OsRng;
use rand::seq::SliceRandom;
use rand::Rng;
use zeroize::Zeroizing;

const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
// Symbols chosen to be easy to find on a phone keyboard.
const SYMBOLS: &str = "!@#$%&*-_=+?.:;,";
// Characters that are easy to mix up when reading: zero/O and one/l/I.
const AMBIGUOUS: &str = "0O1lI";
// The 46 basic kana plus the 25 with dakuten or handakuten (no small kana, no rare ones).
const HIRAGANA: &str =
    "あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをん\
がぎぐげござじずぜぞだぢづでどばびぶべぼぱぴぷぺぽ";
const KATAKANA: &str =
    "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲン\
ガギグゲゴザジズゼゾダヂヅデドバビブベボパピプペポ";
// The 2136 jōyō kanji (the official list of 2010), all in the embedded font.
const KANJI: &str = include_str!("generator/joyo_kanji.txt");

const MAX_LENGTH: usize = 256;

/// Settings for creating one password.
pub struct Config {
    pub length: usize,
    pub lower: bool,
    pub upper: bool,
    pub digits: bool,
    pub symbols: bool,
    pub no_ambiguous: bool,
    pub hiragana: bool,
    pub katakana: bool,
    pub kanji: bool,
}

impl Default for Config {
    /// Twenty characters of letters, digits and symbols; Japanese characters are opt-in.
    fn default() -> Self {
        Self {
            length: 20,
            lower: true,
            upper: true,
            digits: true,
            symbols: true,
            no_ambiguous: false,
            hiragana: false,
            katakana: false,
            kanji: false,
        }
    }
}

/// The enabled character classes, with look-alike characters removed when requested.
fn active_classes(cfg: &Config) -> Result<Vec<Vec<char>>, String> {
    let mut classes = Vec::new();
    for (enabled, set) in [
        (cfg.lower, LOWER),
        (cfg.upper, UPPER),
        (cfg.digits, DIGITS),
        (cfg.symbols, SYMBOLS),
        (cfg.hiragana, HIRAGANA),
        (cfg.katakana, KATAKANA),
        (cfg.kanji, KANJI),
    ] {
        if !enabled {
            continue;
        }
        let chars: Vec<char> = set
            .chars()
            .filter(|c| !(cfg.no_ambiguous && AMBIGUOUS.contains(*c)))
            .collect();
        classes.push(chars);
    }
    if classes.is_empty() {
        return Err("at least one character type must be enabled".to_string());
    }
    Ok(classes)
}

/// How many distinct characters can appear (used to compute the strength).
pub fn pool_size(cfg: &Config) -> Result<usize, String> {
    Ok(active_classes(cfg)?.iter().map(|c| c.len()).sum())
}

/// Creates one password. Guaranteed to contain at least one character of every enabled class.
pub fn generate(cfg: &Config) -> Result<Zeroizing<String>, String> {
    let classes = active_classes(cfg)?;
    if cfg.length > MAX_LENGTH {
        return Err(format!("length must be at most {MAX_LENGTH} characters"));
    }
    if cfg.length < classes.len() {
        return Err(format!(
            "length must be at least {} for the enabled character types",
            classes.len()
        ));
    }

    let mut rng = OsRng;
    let mut chars: Zeroizing<Vec<char>> = Zeroizing::new(Vec::with_capacity(cfg.length));

    // 1) One character from each class, so the "at least one" rule holds.
    for class in &classes {
        chars.push(class[rng.gen_range(0..class.len())]);
    }
    // 2) The rest is drawn from all classes combined.
    let pool: Vec<char> = classes.concat();
    while chars.len() < cfg.length {
        chars.push(pool[rng.gen_range(0..pool.len())]);
    }
    // 3) Shuffle, so the required characters are not always at the front.
    chars.shuffle(&mut rng);

    Ok(Zeroizing::new(chars.iter().collect()))
}

/// Creates a PIN made of digits only.
pub fn generate_pin(length: usize) -> Result<Zeroizing<String>, String> {
    if !(4..=32).contains(&length) {
        return Err("PIN length must be between 4 and 32 digits".to_string());
    }
    let mut rng = OsRng;
    Ok(Zeroizing::new(
        (0..length)
            .map(|_| char::from(b'0' + rng.gen_range(0..10u8)))
            .collect(),
    ))
}

/// Estimated strength in bits: length x log2(number of possible characters).
/// Slightly above the true value because of the "at least one per class" rule.
pub fn entropy_bits(pool_size: usize, length: usize) -> f64 {
    length as f64 * (pool_size as f64).log2()
}

pub fn strength_label(bits: f64) -> &'static str {
    match bits {
        b if b < 40.0 => "weak",
        b if b < 60.0 => "fair",
        b if b < 80.0 => "strong",
        _ => "very strong",
    }
}

/// Splits text every `size` characters, separated by spaces (display only).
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
