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
fn length_matches_request() {
    for length in [4, 20, 64, MAX_LENGTH] {
        assert_eq!(generate(&config(length)).unwrap().chars().count(), length);
    }
}

#[test]
fn always_contains_every_enabled_class() {
    // Length 4 = number of classes, the tightest case.
    for _ in 0..500 {
        let pw = generate(&config(4)).unwrap();
        assert!(pw.chars().any(|c| LOWER.contains(c)));
        assert!(pw.chars().any(|c| UPPER.contains(c)));
        assert!(pw.chars().any(|c| DIGITS.contains(c)));
        assert!(pw.chars().any(|c| SYMBOLS.contains(c)));
    }
}

#[test]
fn no_look_alike_characters() {
    let mut cfg = config(64);
    cfg.no_ambiguous = true;
    for _ in 0..500 {
        let pw = generate(&cfg).unwrap();
        assert!(
            !pw.chars().any(|c| AMBIGUOUS.contains(c)),
            "found: {}",
            pw.as_str()
        );
    }
}

#[test]
fn no_symbols() {
    let mut cfg = config(64);
    cfg.symbols = false;
    for _ in 0..200 {
        let pw = generate(&cfg).unwrap();
        assert!(!pw.chars().any(|c| SYMBOLS.contains(c)));
    }
}

#[test]
fn all_classes_disabled_is_rejected() {
    let mut cfg = config(20);
    cfg.lower = false;
    cfg.upper = false;
    cfg.digits = false;
    cfg.symbols = false;
    assert!(generate(&cfg).is_err());
}

#[test]
fn length_out_of_range_is_rejected() {
    assert!(generate(&config(3)).is_err()); // fewer than the 4 classes
    assert!(generate(&config(MAX_LENGTH + 1)).is_err());
}

#[test]
fn two_passwords_differ() {
    assert_ne!(
        generate(&config(20)).unwrap(),
        generate(&config(20)).unwrap()
    );
}

#[test]
fn pin_is_digits_only_with_requested_length() {
    for _ in 0..200 {
        let pin = generate_pin(6).unwrap();
        assert_eq!(pin.len(), 6);
        assert!(pin.chars().all(|c| c.is_ascii_digit()));
    }
    assert!(generate_pin(3).is_err());
    assert!(generate_pin(33).is_err());
}

#[test]
fn display_grouping() {
    assert_eq!(group("abcdefgh", 4), "abcd efgh");
    assert_eq!(group("abcdefg", 3), "abc def g");
    assert_eq!(group("abcdefg", 0), "abcdefg");
}

#[test]
fn entropy_and_label() {
    // 6-digit PIN: 6 x log2(10) = about 19.93 bits.
    assert!((entropy_bits(10, 6) - 19.93).abs() < 0.01);
    assert_eq!(strength_label(19.9), "weak");
    assert_eq!(strength_label(45.0), "fair");
    assert_eq!(strength_label(70.0), "strong");
    assert_eq!(strength_label(120.0), "very strong");
}

#[test]
fn character_pool_size() {
    assert_eq!(
        pool_size(&config(20)).unwrap(),
        26 + 26 + 10 + SYMBOLS.len()
    );
    let mut cfg = config(20);
    cfg.no_ambiguous = true;
    // Minus 0, O, 1, l, I.
    assert_eq!(pool_size(&cfg).unwrap(), 26 + 26 + 10 + SYMBOLS.len() - 5);
}
