// Integration tests: unusual data (very long passwords, Unicode) and large vaults.

mod common;

use cm::vault::{self, Entry};
use common::{entry, Scratch, FAST, MASTER};
use zeroize::Zeroizing;

#[test]
fn very_long_passwords_for_master_and_entry() {
    let scratch = Scratch::new("long");
    let path = scratch.path("vault.cmv");
    let master = "a-long-passphrase-".repeat(5_000); // about 90 thousand characters
    vault::create(&path, &master, FAST).unwrap();

    let mut opened = vault::open(&path, &master).unwrap();
    let long_secret = "r".repeat(100_000);
    let mut big = entry("big", &long_secret);
    big.notes = "n".repeat(200_000);
    opened.data.add(big).unwrap();
    vault::save(&path, &master, &opened).unwrap();

    let again = vault::open(&path, &master).unwrap();
    assert_eq!(again.data.entries[0].password, long_secret);
    assert_eq!(again.data.entries[0].notes.len(), 200_000);
    // A difference of one character at the far end is still rejected.
    assert!(vault::open(&path, &master[..master.len() - 1]).is_err());
}

#[test]
fn unicode_characters_in_master_names_and_contents() {
    let scratch = Scratch::new("unicode");
    let path = scratch.path("vault.cmv");
    let master = "passphrase-é-銀行-🔑-12";
    vault::create(&path, master, FAST).unwrap();

    let mut opened = vault::open(&path, master).unwrap();
    for name in ["Bañk", "銀行", "🔐 vault", "école"] {
        opened.data.add(entry(name, "secret-é-🔑")).unwrap();
    }
    vault::save(&path, master, &opened).unwrap();

    let again = vault::open(&path, master).unwrap();
    assert_eq!(again.data.entries.len(), 4);
    assert_eq!(again.data.entries[2].password, "secret-é-🔑");
    assert!(again.data.position("ÉCOLE").is_ok()); // Unicode letter case is ignored
    assert_eq!(again.data.search("銀").len(), 1);
    // Name length is counted per character, not per byte.
    assert!(again.data.check_name(&"🔐".repeat(100), None).is_ok());
    assert!(again.data.check_name(&"🔐".repeat(101), None).is_err());
}

#[test]
fn different_unicode_forms_count_as_different_passwords() {
    // A single "é" (U+00E9) and "e" + accent (U+0065 U+0301) look the same but are not the same
    // password; cm does not normalize them. Noted in docs/PANDUAN-HARIAN.md.
    let scratch = Scratch::new("normalization");
    let path = scratch.path("vault.cmv");
    vault::create(&path, "cafe-\u{e9}-1234567", FAST).unwrap();
    assert!(vault::open(&path, "cafe-\u{e9}-1234567").is_ok());
    assert!(vault::open(&path, "cafe-e\u{301}-1234567").is_err());
}

fn thousand_entries() -> Vec<Entry> {
    (0..1000)
        .map(|i| {
            Entry::new(
                format!("entry-{i:04}"),
                format!("user{i}"),
                Zeroizing::new(format!("secret-{i}")),
                format!("https://site{i}.example.test"),
                String::new(),
                1,
            )
        })
        .collect()
}

#[test]
fn a_thousand_entries_are_saved_searched_edited_and_deleted() {
    let scratch = Scratch::new("thousand");
    let path = scratch.path("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let mut opened = vault::open(&path, MASTER).unwrap();
    for e in thousand_entries() {
        opened.data.add(e).unwrap();
    }
    vault::save(&path, MASTER, &opened).unwrap();

    let mut again = vault::open(&path, MASTER).unwrap();
    assert_eq!(again.data.entries.len(), 1000);
    assert_eq!(again.data.search("").len(), 1000);
    assert_eq!(again.data.search("entry-0999").len(), 1);
    let found = again.data.position("ENTRY-0500").unwrap();
    assert_eq!(again.data.entries[found].password, "secret-500");

    again.data.remove("entry-0001").unwrap();
    vault::save(&path, MASTER, &again).unwrap();
    assert_eq!(vault::open(&path, MASTER).unwrap().data.entries.len(), 999);
}

#[test]
fn export_of_a_thousand_entries_is_merged_into_another_vault() {
    let scratch = Scratch::new("thousand-export");
    let source = scratch.path("source.cmv");
    let target = scratch.path("target.cmv");
    let export_file = scratch.path("backup.cmx");
    vault::create(&source, MASTER, FAST).unwrap();
    let mut opened = vault::open(&source, MASTER).unwrap();
    for e in thousand_entries() {
        opened.data.add(e).unwrap();
    }
    vault::export(&export_file, "export-test-98765", &opened).unwrap();

    vault::create(&target, MASTER, FAST).unwrap();
    let mut destination = vault::open(&target, MASTER).unwrap();
    let mut imported = vault::open(&export_file, "export-test-98765").unwrap();
    let report = destination
        .data
        .merge(std::mem::take(&mut imported.data.entries), false);
    assert_eq!((report.added, report.skipped), (1000, 0));

    let again = std::mem::take(&mut opened.data.entries);
    let report = destination.data.merge(again, false);
    assert_eq!((report.added, report.skipped), (0, 1000));
    assert_eq!(destination.data.entries.len(), 1000);
}
