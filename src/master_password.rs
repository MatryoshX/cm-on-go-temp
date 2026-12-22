// The strength rule for a new master password, and a passphrase suggestion (CP27).
//
// Whoever steals the vault file can guess master passwords on their own computer, so the delay
// after wrong attempts does not help there; only an unpredictable password does. The check
// refuses the obvious patterns. It cannot prove that a password is strong: a name or a sentence
// from a song may pass. Only a randomly chosen password, such as `passphrase`, is known to be
// strong. Existing vaults are not affected: the rule applies when a password is chosen.

use rand::rngs::OsRng;
use rand::seq::SliceRandom;
use zeroize::Zeroizing;

const MIN_CHARS: usize = 12;
const MIN_DISTINCT_CHARS: usize = 6;
/// What must be left after common words and sequences are taken out.
const MIN_OTHER_CHARS: usize = 6;
/// "A word and then numbers" shorter than this is refused.
const MIN_WORD_AND_TAIL_CHARS: usize = 20;
/// The shortest piece of a sequence that counts as one.
const MIN_RUN_CHARS: usize = 4;

/// Five words of 7776 are about 64 bits.
pub const PASSPHRASE_WORDS: usize = 5;

/// The EFF large word list, one word per line (see docs/WORDLIST.md).
const WORD_LIST: &str = include_str!("master_password/eff_large_wordlist.txt");

const COMMON_WORDS: [&str; 25] = [
    "password",
    "passw0rd",
    "p@ssword",
    "qwerty",
    "admin",
    "welcome",
    "letmein",
    "iloveyou",
    "monkey",
    "dragon",
    "sunshine",
    "princess",
    "football",
    "master",
    "secret",
    "login",
    "rahasia",
    "katasandi",
    "sandi",
    "sayang",
    "bismillah",
    "indonesia",
    "alhamdulillah",
    "cinta",
    "merdeka",
];

/// Orders people type without thinking; each also counts backwards.
const SEQUENCES: [&str; 6] = [
    "abcdefghijklmnopqrstuvwxyz",
    "01234567890",
    "qwertyuiop",
    "asdfghjkl",
    "zxcvbnm",
    "1qaz2wsx3edc4rfv5tgb",
];

/// Accepts a new master password or says what is wrong with it, as the end of a sentence that
/// starts with "master password".
pub fn check(password: &str) -> Result<(), &'static str> {
    let lower: Zeroizing<Vec<char>> =
        Zeroizing::new(password.chars().flat_map(char::to_lowercase).collect());
    if password.chars().count() < MIN_CHARS {
        Err("must be at least 12 characters")
    } else if distinct(&lower) < MIN_DISTINCT_CHARS {
        Err("uses too few different characters")
    } else if lower
        .iter()
        .all(|&c| c.is_ascii_digit() || " .-/_".contains(c))
    {
        Err("is only numbers; dates and phone numbers are easy to guess")
    } else if is_repeated(&lower) {
        Err("is one short piece repeated")
    } else if unpredictable_chars(&lower) < MIN_OTHER_CHARS {
        Err("is mostly a common word or a keyboard or alphabet sequence")
    } else if is_word_and_tail(&lower) {
        Err("is one word followed by numbers or symbols")
    } else {
        Ok(())
    }
}

/// Random words from the list, separated by spaces.
pub fn passphrase() -> Zeroizing<String> {
    let words: Vec<&str> = WORD_LIST.lines().collect();
    loop {
        let mut phrase = Zeroizing::new(String::new());
        for _ in 0..PASSPHRASE_WORDS {
            if !phrase.is_empty() {
                phrase.push(' ');
            }
            phrase.push_str(
                words
                    .choose(&mut OsRng)
                    .expect("the word list is not empty"),
            );
        }
        // A draw such as the same short word five times is thrown away.
        if check(&phrase).is_ok() {
            return phrase;
        }
    }
}

fn distinct(chars: &[char]) -> usize {
    let mut seen = Zeroizing::new(chars.to_vec());
    seen.sort_unstable();
    seen.dedup();
    seen.len()
}

/// "abc1abc1abc1": every character equals the one `period` places before it.
fn is_repeated(chars: &[char]) -> bool {
    (1..=chars.len() / 2).any(|period| (period..chars.len()).all(|i| chars[i] == chars[i - period]))
}

/// How many characters belong to no common word and no sequence.
fn unpredictable_chars(chars: &[char]) -> usize {
    let (mut at, mut others) = (0, 0);
    while at < chars.len() {
        let skip = predictable_prefix(&chars[at..]);
        others += usize::from(skip == 0);
        at += skip.max(1);
    }
    others
}

/// The length of the longest common word or sequence that `chars` starts with, or 0.
fn predictable_prefix(chars: &[char]) -> usize {
    let starts_with =
        |word: &str| chars.len() >= word.len() && word.chars().zip(chars).all(|(a, &b)| a == b);
    let word = COMMON_WORDS
        .into_iter()
        .filter(|word| starts_with(word))
        .map(str::len)
        .max()
        .unwrap_or(0);
    let run = SEQUENCES
        .iter()
        .flat_map(|sequence| [sequence.to_string(), sequence.chars().rev().collect()])
        .map(|sequence| {
            (MIN_RUN_CHARS..=chars.len().min(sequence.len()))
                .rev()
                .find(|&length| {
                    let start: Zeroizing<String> = Zeroizing::new(chars[..length].iter().collect());
                    sequence.contains(start.as_str())
                })
                .unwrap_or(0)
        })
        .max()
        .unwrap_or(0);
    word.max(run)
}

/// "Soekarno1945!": letters, then only digits and symbols, and not long.
fn is_word_and_tail(chars: &[char]) -> bool {
    let word = chars.iter().take_while(|c| c.is_alphabetic()).count();
    let tail = &chars[word..];
    chars.len() < MIN_WORD_AND_TAIL_CHARS
        && word > 0
        && !tail.is_empty()
        && tail
            .iter()
            .all(|c| !c.is_alphabetic() && !c.is_whitespace())
}

#[cfg(test)]
mod tests;
