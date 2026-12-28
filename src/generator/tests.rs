use super::*;

fn config(length: usize) -> Config {
    Config {
        length,
        ..Config::default()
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

fn japanese(length: usize) -> Config {
    Config {
        length,
        lower: false,
        upper: false,
        digits: false,
        symbols: false,
        hiragana: true,
        katakana: true,
        kanji: true,
        ..Config::default()
    }
}

#[test]
fn kanji_list_is_the_2136_distinct_joyo_kanji() {
    let kanji: Vec<char> = KANJI.chars().collect();
    assert_eq!(kanji.len(), 2136);
    let distinct: std::collections::HashSet<_> = kanji.iter().collect();
    assert_eq!(distinct.len(), 2136);
    // Every one is a unified ideograph from the basic block, which the embedded font covers.
    assert!(kanji.iter().all(|c| ('\u{4E00}'..='\u{9FFF}').contains(c)));
    // Spot checks: added in 2010 (熊 鬱), present since 1981 (亜), dropped in 2010 (匁).
    assert!(KANJI.contains(['熊', '鬱', '亜']));
    assert!(!KANJI.contains('匁'));
}

#[test]
fn kana_sets_hold_71_distinct_characters_each() {
    for (set, first, last) in [(HIRAGANA, 'あ', 'ん'), (KATAKANA, 'ア', 'ン')] {
        let distinct: std::collections::HashSet<_> = set.chars().collect();
        assert_eq!(set.chars().count(), 71);
        assert_eq!(distinct.len(), 71);
        assert!(set.starts_with(first) && set.contains(last));
    }
}

#[test]
fn japanese_classes_are_opt_in() {
    for _ in 0..200 {
        let pw = generate(&config(64)).unwrap();
        assert!(pw.is_ascii());
    }
}

#[test]
fn japanese_password_contains_every_enabled_class() {
    // Length 3 = number of classes, the tightest case.
    for _ in 0..500 {
        let pw = generate(&japanese(3)).unwrap();
        assert!(pw.chars().any(|c| HIRAGANA.contains(c)));
        assert!(pw.chars().any(|c| KATAKANA.contains(c)));
        assert!(pw.chars().any(|c| KANJI.contains(c)));
    }
}

#[test]
fn japanese_only_password_has_the_requested_length() {
    let pw = generate(&japanese(40)).unwrap();
    assert_eq!(pw.chars().count(), 40);
    assert!(pw
        .chars()
        .all(|c| HIRAGANA.contains(c) || KATAKANA.contains(c) || KANJI.contains(c)));
}

#[test]
fn pool_size_counts_the_japanese_characters() {
    assert_eq!(pool_size(&japanese(20)).unwrap(), 71 + 71 + 2136);
    let mut mixed = config(20);
    mixed.kanji = true;
    assert_eq!(
        pool_size(&mixed).unwrap(),
        26 + 26 + 10 + SYMBOLS.len() + 2136
    );
    // A kanji alone adds about 11 bits, a lowercase letter about 4.7.
    let kanji_only = Config {
        length: 10,
        lower: false,
        upper: false,
        digits: false,
        symbols: false,
        kanji: true,
        ..Config::default()
    };
    let bits = entropy_bits(pool_size(&kanji_only).unwrap(), 10);
    assert!((110.0..111.0).contains(&bits), "{bits}");
}

#[test]
fn ambiguity_filter_leaves_japanese_characters_alone() {
    let mut cfg = japanese(8);
    cfg.no_ambiguous = true;
    assert_eq!(pool_size(&cfg).unwrap(), 71 + 71 + 2136);
}

fn latin_and_kanji(length: usize, kanji_count: Option<usize>) -> Config {
    Config {
        length,
        kanji: true,
        kanji_count,
        ..Config::default()
    }
}

fn kanji_in(password: &str) -> usize {
    password.chars().filter(|c| KANJI.contains(*c)).count()
}

#[test]
fn the_kanji_count_is_exact_and_even_by_default() {
    for _ in 0..200 {
        // Five classes and twenty characters: four of them kanji.
        assert_eq!(kanji_in(&generate(&latin_and_kanji(20, None)).unwrap()), 4);
        let chosen = latin_and_kanji(20, Some(16));
        let password = generate(&chosen).unwrap();
        assert_eq!(password.chars().count(), 20);
        assert_eq!(kanji_in(&password), 16);
    }
}

#[test]
fn a_kanji_count_that_leaves_no_room_is_refused() {
    // Four other classes need one position each.
    assert_eq!(kanji_range(&latin_and_kanji(20, None)), Some(1..=16));
    for count in [0, 17, 21] {
        assert!(generate(&latin_and_kanji(20, Some(count))).is_err());
    }
}

#[test]
fn kanji_alone_fill_the_whole_password() {
    let mut cfg = japanese(12);
    cfg.hiragana = false;
    cfg.katakana = false;
    assert_eq!(kanji_range(&cfg), None);
    assert_eq!(kanji_in(&generate(&cfg).unwrap()), 12);
    cfg.kanji_count = Some(3);
    assert!(generate(&cfg).is_err());
}

#[test]
fn the_strength_accounts_for_the_kanji_count() {
    // ROADMAP-V5, section 4: about 157 bits with 4 kanji in 20 characters.
    let bits = password_bits(&latin_and_kanji(20, None)).unwrap();
    assert!((156.5..157.6).contains(&bits), "{bits}");
    // Without kanji it is length x log2(pool), as before.
    let cfg = config(20);
    let plain = entropy_bits(pool_size(&cfg).unwrap(), 20);
    assert!((password_bits(&cfg).unwrap() - plain).abs() < 1e-9);
}
