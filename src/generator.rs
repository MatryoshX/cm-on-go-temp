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
use std::ops::RangeInclusive;
use zeroize::Zeroizing;

const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
// Symbols chosen to be easy to find on a phone keyboard.
const SYMBOLS: &str = "!@#$%&*-_=+?.:;,";
// Characters that are easy to mix up when reading: zero/O and one/l/I.
const AMBIGUOUS: &str = "0O1lI";
// The 46 basic kana plus the 25 with dakuten or handakuten (no small kana, no rare ones).
pub(crate) const HIRAGANA: &str =
    "あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをん\
がぎぐげござじずぜぞだぢづでどばびぶべぼぱぴぷぺぽ";
pub(crate) const KATAKANA: &str =
    "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲン\
ガギグゲゴザジズゼゾダヂヅデドバビブベボパピプペポ";
// The 2136 jōyō kanji (the official list of 2010), all in the embedded font.
const KANJI: &str = include_str!("generator/joyo_kanji.txt");

pub const MAX_LENGTH: usize = 256;
pub const PIN_LENGTHS: std::ops::RangeInclusive<usize> = 4..=32;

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
    /// How many characters are kanji; `None` for an even share. Only used with `kanji`.
    pub kanji_count: Option<usize>,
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
            kanji_count: None,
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

/// How many distinct characters can appear.
pub fn pool_size(cfg: &Config) -> Result<usize, String> {
    Ok(active_classes(cfg)?.iter().map(|c| c.len()).sum())
}

/// The kanji counts that leave room for one character of every other class. `None` when there is
/// nothing to choose: kanji are off, they are the only class, or the length is too short.
pub fn kanji_range(cfg: &Config) -> Option<RangeInclusive<usize>> {
    let classes = active_classes(cfg).ok()?.len();
    let most = (cfg.length + 1).checked_sub(classes)?;
    (cfg.kanji && classes > 1 && most >= 1).then_some(1..=most)
}

/// The kanji count used when none is chosen: the length shared evenly between the classes.
pub fn default_kanji_count(cfg: &Config) -> usize {
    let classes = active_classes(cfg).map_or(1, |classes| classes.len());
    (cfg.length / classes).max(1)
}

/// One group of positions: `count` characters drawn from `pool`, at least one per class in it.
struct Part {
    classes: Vec<Vec<char>>,
    count: usize,
}

/// The kanji get their own part with an exact count, so that 2136 of them do not crowd out the
/// other classes (CP34). Everything else shares the remaining positions.
fn parts(cfg: &Config) -> Result<Vec<Part>, String> {
    let mut classes = active_classes(cfg)?;
    if cfg.length > MAX_LENGTH {
        return Err(format!("length must be at most {MAX_LENGTH} characters"));
    }
    if cfg.length < classes.len() {
        return Err(format!(
            "length must be at least {} for the enabled character types",
            classes.len()
        ));
    }
    let Some(range) = kanji_range(cfg) else {
        if cfg.kanji && cfg.kanji_count.is_some_and(|count| count != cfg.length) {
            return Err("with only kanji enabled, every character is a kanji".to_string());
        }
        return Ok(vec![Part {
            classes,
            count: cfg.length,
        }]);
    };
    let count = cfg.kanji_count.unwrap_or_else(|| default_kanji_count(cfg));
    if !range.contains(&count) {
        return Err(format!(
            "kanji count must be between {} and {}",
            range.start(),
            range.end()
        ));
    }
    // `active_classes` lists the kanji last.
    let kanji = classes.split_off(classes.len() - 1);
    Ok(vec![
        Part {
            classes: kanji,
            count,
        },
        Part {
            classes,
            count: cfg.length - count,
        },
    ])
}

/// Creates one password. Guaranteed to contain at least one character of every enabled class.
pub fn generate(cfg: &Config) -> Result<Zeroizing<String>, String> {
    let parts = parts(cfg)?;
    let mut rng = OsRng;
    let mut chars: Zeroizing<Vec<char>> = Zeroizing::new(Vec::with_capacity(cfg.length));

    for part in &parts {
        let end = chars.len() + part.count;
        // 1) One character from each class, so the "at least one" rule holds.
        for class in &part.classes {
            chars.push(class[rng.gen_range(0..class.len())]);
        }
        // 2) The rest of the part is drawn from its classes combined.
        let pool: Vec<char> = part.classes.concat();
        while chars.len() < end {
            chars.push(pool[rng.gen_range(0..pool.len())]);
        }
    }
    // 3) Shuffle, so neither the required characters nor the kanji are always at the front.
    chars.shuffle(&mut rng);

    Ok(Zeroizing::new(chars.iter().collect()))
}

/// Estimated strength of a password in bits: the choices within each part, plus which positions
/// hold the kanji. Slightly above the true value because of the "at least one per class" rule.
pub fn password_bits(cfg: &Config) -> Result<f64, String> {
    let parts = parts(cfg)?;
    let mut bits: f64 = parts
        .iter()
        .map(|part| entropy_bits(part.classes.iter().map(Vec::len).sum(), part.count))
        .sum();
    if let [kanji, _] = parts.as_slice() {
        // log2 of "length choose count".
        for i in 0..kanji.count {
            bits += ((cfg.length - i) as f64 / (i + 1) as f64).log2();
        }
    }
    Ok(bits)
}

/// Creates a PIN made of digits only.
pub fn generate_pin(length: usize) -> Result<Zeroizing<String>, String> {
    if !PIN_LENGTHS.contains(&length) {
        return Err("PIN length must be between 4 and 32 digits".to_string());
    }
    let mut rng = OsRng;
    Ok(Zeroizing::new(
        (0..length)
            .map(|_| char::from(b'0' + rng.gen_range(0..10u8)))
            .collect(),
    ))
}

/// Bits of `length` independent characters: length x log2(number of possible characters).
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
