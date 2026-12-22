use super::*;

#[test]
fn a_short_password_is_refused() {
    assert!(check("Vq7#mZp2!wK").unwrap_err().contains("12 characters"));
}

#[test]
fn few_different_characters_are_refused() {
    for weak in ["aaaaaaaaaaaa", "abababababab", "Mississippi1"] {
        assert!(check(weak).unwrap_err().contains("different"), "{weak}");
    }
}

#[test]
fn numbers_alone_are_refused() {
    for weak in ["194508171945", "0812-3456-7890", "17 08 1945 2026"] {
        assert!(check(weak).unwrap_err().contains("numbers"), "{weak}");
    }
}

#[test]
fn a_repeated_piece_is_refused() {
    for weak in ["kucing7kucing7", "Xy9#qLXy9#qLXy"] {
        assert!(check(weak).unwrap_err().contains("repeated"), "{weak}");
    }
}

#[test]
fn common_words_and_sequences_are_refused() {
    for weak in [
        "password1234",
        "Password2026!",
        "qwertyuiop12",
        "1qaz2wsx3edc",
        "abcdefgh7654",
        "rahasia123456",
        "iloveyou-qwerty",
    ] {
        assert!(check(weak).unwrap_err().contains("common"), "{weak}");
    }
}

#[test]
fn one_word_with_a_tail_is_refused() {
    for weak in ["Soekarno1945!", "kupukupu2001"] {
        assert!(check(weak).unwrap_err().contains("one word"), "{weak}");
    }
}

#[test]
fn unpredictable_passwords_are_accepted() {
    for strong in [
        "Vq7#mZp2!wKe",
        "correct horse battery staple",
        "kqzvtrwplmhd",
        "meja biru terbang ke pasar",
        "my password is a purple giraffe",
    ] {
        assert_eq!(check(strong), Ok(()), "{strong}");
    }
}

#[test]
fn the_word_list_is_the_complete_eff_large_list() {
    let words: Vec<&str> = WORD_LIST.lines().collect();
    assert_eq!(words.len(), 7776);
    assert!(words.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!((words[0], words[7775]), ("abacus", "zoom"));
}

#[test]
fn a_suggested_passphrase_has_five_listed_words_and_passes_the_check() {
    for _ in 0..200 {
        let phrase = passphrase();
        let words: Vec<&str> = phrase.split(' ').collect();
        assert_eq!(words.len(), PASSPHRASE_WORDS);
        assert!(words.iter().all(|w| WORD_LIST.lines().any(|l| l == *w)));
        assert_eq!(check(&phrase), Ok(()));
    }
}

#[test]
fn suggestions_differ() {
    assert_ne!(*passphrase(), *passphrase());
}
