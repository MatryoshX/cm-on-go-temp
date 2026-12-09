use super::*;

fn entry(name: &str, username: &str) -> Entry {
    Entry::new(
        name.to_string(),
        "",
        username.to_string(),
        Zeroizing::new("test-secret".to_string()),
        "https://example.test".to_string(),
        "test note".to_string(),
        100,
    )
}

fn data(entries: Vec<Entry>) -> VaultData {
    VaultData {
        created_at: 1,
        entries,
    }
}

#[test]
fn new_entry_is_created_and_updated_at_the_same_time() {
    let e = entry("bank", "budi");
    assert_eq!((e.created_at, e.updated_at), (100, 100));
    assert_eq!(e.password, "test-secret");
}

#[test]
fn changing_the_password() {
    let mut e = entry("bank", "budi");
    e.set_password(Zeroizing::new("brand-new".to_string()));
    assert_eq!(e.password, "brand-new");
}

#[test]
fn names_are_looked_up_case_insensitively() {
    let d = data(vec![entry("Bank", "a"), entry("Email", "b")]);
    assert_eq!(d.position("eMAIL").unwrap(), 1);
    assert!(matches!(
        d.position("social"),
        Err(VaultError::EntryNotFound(_))
    ));
}

#[test]
fn new_names_are_checked() {
    let d = data(vec![entry("Bank", "a"), entry("Email", "b")]);
    assert!(d.check_name("Social", None).is_ok());
    assert!(matches!(
        d.check_name("", None),
        Err(VaultError::InvalidEntry(_))
    ));
    assert!(matches!(
        d.check_name(&"x".repeat(MAX_NAME_CHARS + 1), None),
        Err(VaultError::InvalidEntry(_))
    ));
    assert!(d.check_name(&"x".repeat(MAX_NAME_CHARS), None).is_ok());
    // A name already in use is rejected, except by the entry being edited itself.
    assert!(matches!(
        d.check_name("BANK", None),
        Err(VaultError::EntryExists(_))
    ));
    assert!(d.check_name("BANK", Some(0)).is_ok());
    assert!(d.check_name("BANK", Some(1)).is_err());
}

#[test]
fn search_covers_all_fields_except_the_password() {
    let d = data(vec![entry("Bank", "budi"), entry("Email", "sari")]);
    assert_eq!(d.search("ban").len(), 1); // name
    assert_eq!(d.search("SARI").len(), 1); // username, letter case ignored
    assert_eq!(d.search("example.test").len(), 2); // URL
    assert_eq!(d.search("test note").len(), 2); // notes
    assert!(d.search("test-secret").is_empty()); // password is not searched
}

#[test]
fn search_is_sorted_by_name_and_empty_means_all() {
    let d = data(vec![
        entry("zebra", "a"),
        entry("Apple", "b"),
        entry("mango", "c"),
    ]);
    let names: Vec<&str> = d.search("").iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["Apple", "mango", "zebra"]);
}

#[test]
fn add_rejects_duplicate_names() {
    let mut d = data(vec![entry("Bank", "a")]);
    d.add(entry("Email", "b")).unwrap();
    assert!(matches!(
        d.add(entry("bank", "c")),
        Err(VaultError::EntryExists(_))
    ));
    assert_eq!(d.entries.len(), 2);
}

#[test]
fn update_applies_changes_and_time() {
    let mut d = data(vec![entry("Bank", "budi")]);
    let changes = Changes {
        rename: Some("  Main Bank ".to_string()),
        username: Some(String::new()),
        password: Some(Zeroizing::new("brand-new".to_string())),
        ..Changes::default()
    };
    let e = d.update("bank", changes, 500).unwrap();
    assert_eq!(e.name, "Main Bank");
    assert_eq!(e.username, "");
    assert_eq!(e.url, "https://example.test"); // not mentioned = unchanged
    assert_eq!(e.password, "brand-new");
    assert_eq!((e.created_at, e.updated_at), (100, 500));
}

#[test]
fn failed_update_changes_nothing() {
    let mut d = data(vec![entry("Bank", "a"), entry("Email", "b")]);
    let changes = Changes {
        rename: Some("email".to_string()),
        username: Some("other".to_string()),
        ..Changes::default()
    };
    assert!(matches!(
        d.update("Bank", changes, 500),
        Err(VaultError::EntryExists(_))
    ));
    assert_eq!(
        (d.entries[0].username.as_str(), d.entries[0].updated_at),
        ("a", 100)
    );
    assert!(matches!(
        d.update("social", Changes::default(), 500),
        Err(VaultError::EntryNotFound(_))
    ));
}

#[test]
fn remove_entry() {
    let mut d = data(vec![entry("Bank", "a"), entry("Email", "b")]);
    assert_eq!(d.remove("BANK").unwrap().name, "Bank");
    assert_eq!(d.entries.len(), 1);
    assert!(d.remove("bank").is_err());
}

#[test]
fn merge_adds_new_entries_and_skips_conflicts() {
    let mut d = data(vec![entry("Bank", "old")]);
    let incoming = vec![entry("bank", "incoming"), entry("Email", "b")];
    let report = d.merge(incoming, false);
    assert_eq!(
        report,
        MergeReport {
            added: 1,
            replaced: 0,
            skipped: 1
        }
    );
    assert_eq!(d.entries.len(), 2);
    assert_eq!(d.entries[0].username, "old");
}

#[test]
fn merge_with_replace_overwrites_conflicting_entries() {
    let mut d = data(vec![entry("Bank", "old")]);
    let report = d.merge(vec![entry("bank", "incoming")], true);
    assert_eq!(
        report,
        MergeReport {
            added: 0,
            replaced: 1,
            skipped: 0
        }
    );
    assert_eq!(d.entries.len(), 1);
    assert_eq!(d.entries[0].username, "incoming");
}

fn in_service(name: &str, service: &str) -> Entry {
    let mut e = entry(name, "budi");
    e.service = service.to_string();
    e
}

#[test]
fn service_is_trimmed_and_limited() {
    let e = Entry::new(
        "bank".to_string(),
        "  GitHub ",
        String::new(),
        Zeroizing::new("test-secret".to_string()),
        String::new(),
        String::new(),
        1,
    );
    assert_eq!(e.service, "GitHub");
    assert!(VaultData::check_service(&"x".repeat(MAX_SERVICE_CHARS)).is_ok());
    assert!(matches!(
        VaultData::check_service(&"x".repeat(MAX_SERVICE_CHARS + 1)),
        Err(VaultError::InvalidEntry(_))
    ));
    let mut d = data(vec![]);
    let too_long = in_service("bank", &"x".repeat(MAX_SERVICE_CHARS + 1));
    assert!(d.add(too_long).is_err() && d.entries.is_empty());
}

#[test]
fn entries_of_one_service_are_listed_together() {
    let d = data(vec![
        in_service("work", "GitHub"),
        entry("Bank", "a"),
        in_service("personal", "github"),
        entry("Zeta", "b"),
        in_service("mail", "Gmail"),
    ]);
    let names: Vec<&str> = d.search("").iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["Bank", "personal", "work", "mail", "Zeta"]);
}

#[test]
fn search_matches_the_service_too() {
    let d = data(vec![in_service("work", "GitHub"), entry("Bank", "a")]);
    let found = d.search("hub");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "work");
}

#[test]
fn in_service_ignores_letter_case() {
    let d = data(vec![
        in_service("b", "GitHub"),
        in_service("a", "github"),
        in_service("c", "Gmail"),
        entry("d", "x"),
    ]);
    let names: Vec<&str> = d
        .in_service("GITHUB")
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    assert_eq!(names, ["a", "b"]);
    assert!(d.in_service("none").is_empty());
}

#[test]
fn update_changes_and_clears_the_service() {
    let mut d = data(vec![entry("Bank", "a")]);
    let set = Changes {
        service: Some(" Gmail ".to_string()),
        ..Changes::default()
    };
    assert_eq!(d.update("bank", set, 500).unwrap().service, "Gmail");
    let unchanged = Changes::default();
    assert_eq!(d.update("bank", unchanged, 501).unwrap().service, "Gmail");
    let clear = Changes {
        service: Some(String::new()),
        ..Changes::default()
    };
    assert_eq!(d.update("bank", clear, 502).unwrap().service, "");
    let too_long = Changes {
        service: Some("x".repeat(MAX_SERVICE_CHARS + 1)),
        ..Changes::default()
    };
    assert!(d.update("bank", too_long, 503).is_err());
}

#[test]
fn an_entry_saved_before_services_existed_still_loads() {
    let old = r#"{"name":"bank","username":"u","password":"p","url":"","notes":"","created_at":1,"updated_at":2}"#;
    let e: Entry = serde_json::from_str(old).unwrap();
    assert_eq!(e.service, "");
    assert_eq!(e.password, "p");
}
