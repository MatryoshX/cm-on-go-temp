use super::test_support::{scratch_dir, FAST};
use super::*;

const PASSWORD: &str = "test-password-12345";

fn empty_data() -> VaultData {
    VaultData {
        created_at: 1_700_000_000,
        entries: Vec::new(),
    }
}

fn sealed_with(data: &VaultData, password: &str) -> Vec<u8> {
    let protection = Protection::from_password(password, &FAST).unwrap();
    seal(data, &FAST, &protection).unwrap()
}

fn sealed() -> Vec<u8> {
    sealed_with(&empty_data(), PASSWORD)
}

#[test]
fn opens_with_the_right_password() {
    let vault = unseal(&sealed(), PASSWORD).unwrap();
    assert_eq!(vault.data.created_at, 1_700_000_000);
    assert_eq!(vault.params.iterations, 1);
    assert_eq!(vault.file_version(), FORMAT_VERSION);
}

#[test]
fn wrong_password_is_rejected() {
    let result = unseal(&sealed(), "test-password-12346");
    assert!(matches!(result, Err(VaultError::WrongPasswordOrCorrupt)));
}

#[test]
fn changing_any_single_byte_is_rejected() {
    let original = sealed();
    for i in 0..original.len() {
        let mut broken = original.clone();
        broken[i] ^= 0x01;
        assert!(unseal(&broken, PASSWORD).is_err(), "byte {i} got through");
    }
}

#[test]
fn truncated_or_extended_file_is_rejected() {
    let original = sealed();
    for length in 0..original.len() {
        assert!(
            unseal(&original[..length], PASSWORD).is_err(),
            "{length} bytes got through"
        );
    }
    let mut longer = original;
    longer.push(0);
    assert!(unseal(&longer, PASSWORD).is_err());
}

#[test]
fn modified_header_is_rejected_even_if_still_valid() {
    // Iterations 1 -> 2 is still a legal parameter, but the header differs from the wrapped one.
    let mut broken = sealed();
    broken[14] = 2;
    assert!(matches!(
        unseal(&broken, PASSWORD),
        Err(VaultError::WrongPasswordOrCorrupt)
    ));
}

#[test]
fn two_vaults_with_the_same_contents_differ_on_disk() {
    assert_ne!(sealed(), sealed());
}

#[test]
fn create_then_open_from_file() {
    let dir = scratch_dir("vault");
    let path = dir.join("vault.cmv");

    assert!(matches!(
        open(&path, PASSWORD),
        Err(VaultError::NotFound(_))
    ));
    create(&path, PASSWORD, FAST).unwrap();
    assert!(open(&path, PASSWORD).is_ok());
    assert!(matches!(
        create(&path, PASSWORD, FAST),
        Err(VaultError::AlreadyExists(_))
    ));
    assert!(open(&path, "wrong-wrong-wrong").is_err());

    std::fs::remove_dir_all(&dir).unwrap();
}

fn sample_entry() -> Entry {
    Entry::new(
        "bank".to_string(),
        "",
        "budi".to_string(),
        Zeroizing::new("test-secret".to_string()),
        String::new(),
        String::new(),
        1_700_000_100,
    )
}

#[test]
fn entries_are_saved_and_read_back() {
    let data = VaultData {
        created_at: 1,
        entries: vec![sample_entry()],
    };
    let vault = unseal(&sealed_with(&data, PASSWORD), PASSWORD).unwrap();
    let entry = &vault.data.entries[0];
    assert_eq!(entry.name, "bank");
    assert_eq!(entry.password, "test-secret");
    assert_eq!(entry.updated_at, 1_700_000_100);
}

#[test]
fn cp2_vault_contents_without_entry_list_still_read() {
    // Exactly the JSON shape CP2 wrote: only `created_at`.
    let data: VaultData = serde_json::from_str(r#"{"created_at":1700000000}"#).unwrap();
    assert_eq!(data.created_at, 1_700_000_000);
    assert!(data.entries.is_empty());
}

#[test]
fn save_writes_changes_and_leaves_the_old_version_in_bak() {
    let dir = scratch_dir("vault-save");
    let path = dir.join("vault.cmv");
    let bak = dir.join("vault.cmv.bak");

    create(&path, PASSWORD, FAST).unwrap();
    let mut vault = open(&path, PASSWORD).unwrap();
    vault.data.entries.push(sample_entry());
    assert!(save(&path, &vault).unwrap().is_none());

    assert_eq!(open(&path, PASSWORD).unwrap().data.entries.len(), 1);
    assert!(open(&bak, PASSWORD).unwrap().data.entries.is_empty());

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn saving_keeps_the_key_material_and_only_renews_the_data_nonce() {
    let dir = scratch_dir("vault-save-keys");
    let path = dir.join("vault.cmv");
    create(&path, PASSWORD, FAST).unwrap();
    let before = std::fs::read(&path).unwrap();

    let mut vault = open(&path, PASSWORD).unwrap();
    vault.data.entries.push(sample_entry());
    save(&path, &vault).unwrap();
    let after = std::fs::read(&path).unwrap();

    // Salt, wrap nonce, and wrapped key are the same: no new Argon2id run and no new key.
    let nonce_at = HEADER_LEN - NONCE_LEN;
    assert_eq!(before[..nonce_at], after[..nonce_at]);
    assert_ne!(before[nonce_at..HEADER_LEN], after[nonce_at..HEADER_LEN]);
    // A second session that only holds the file and the password reads the saved contents.
    assert_eq!(open(&path, PASSWORD).unwrap().data.entries.len(), 1);

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn changing_the_password_kills_the_old_one_in_vault_and_bak() {
    const NEW: &str = "new-password-9876";
    let dir = scratch_dir("vault-passwd");
    let path = dir.join("vault.cmv");
    let bak = dir.join("vault.cmv.bak");

    create(&path, PASSWORD, FAST).unwrap();
    let mut vault = open(&path, PASSWORD).unwrap();
    vault.data.entries.push(sample_entry());
    save(&path, &vault).unwrap(); // now .bak exists and uses the old password
    change_password(&path, NEW, &mut vault).unwrap();

    for file in [&path, &bak] {
        assert!(open(file, PASSWORD).is_err());
        assert_eq!(open(file, NEW).unwrap().data.entries.len(), 1);
    }
    // The vault in memory now belongs to the new password: it saves without asking again.
    vault.data.entries.push(sample_entry());
    save(&path, &vault).unwrap();
    assert_eq!(open(&path, NEW).unwrap().data.entries.len(), 2);

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn changing_the_password_makes_a_new_data_key() {
    const NEW: &str = "new-password-9876";
    let dir = scratch_dir("vault-passwd-dek");
    let path = dir.join("vault.cmv");
    let old_copy = dir.join("old-copy.cmv");

    create(&path, PASSWORD, FAST).unwrap();
    std::fs::copy(&path, &old_copy).unwrap();
    let mut vault = open(&path, PASSWORD).unwrap();
    change_password(&path, NEW, &mut vault).unwrap();

    // Someone with the old copy and the old password knows the old data key, which must be
    // useless against the new file.
    let old_key = open(&old_copy, PASSWORD).unwrap().protection.dek;
    assert_ne!(*old_key, *vault.protection.dek);
    assert_ne!(*old_key, *open(&path, NEW).unwrap().protection.dek);

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn export_opens_with_the_export_password_and_does_not_overwrite() {
    const EXPORT: &str = "export-password-4321";
    let dir = scratch_dir("vault-export");
    let path = dir.join("vault.cmv");
    let file = dir.join("copy.cmx");

    create(&path, PASSWORD, FAST).unwrap();
    let mut vault = open(&path, PASSWORD).unwrap();
    vault.data.entries.push(sample_entry());
    export(&file, EXPORT, &vault).unwrap();

    // The export password differs from the master; the master password does not open the export.
    assert!(open(&file, PASSWORD).is_err());
    let copy = open(&file, EXPORT).unwrap();
    assert_eq!(copy.data.entries.len(), 1);
    assert_eq!(copy.data.entries[0].password, "test-secret");
    assert_eq!(copy.params.iterations, vault.params.iterations);
    // The export has its own data key, so it shares nothing with the vault's keys.
    assert_ne!(*copy.protection.dek, *vault.protection.dek);

    // It does not overwrite, and leaves no temporary file or .bak behind.
    assert!(matches!(
        export(&file, EXPORT, &vault),
        Err(VaultError::AlreadyExists(_))
    ));
    assert!(!dir.join("copy.cmx.tmp").exists() && !dir.join("copy.cmx.bak").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn repeated_wrong_passwords_trigger_a_delay_and_success_resets_it() {
    let dir = scratch_dir("vault-throttle");
    let path = dir.join("vault.cmv");
    create(&path, PASSWORD, FAST).unwrap();

    for _ in 0..2 {
        assert!(matches!(
            open_throttled(&path, "wrong-wrong-wrong"),
            Err(VaultError::WrongPasswordOrCorrupt)
        ));
    }
    // A success in between resets the count.
    assert!(open_throttled(&path, PASSWORD).is_ok());
    for _ in 0..3 {
        let _ = open_throttled(&path, "wrong-wrong-wrong");
    }
    // After three consecutive failures, even the right password is refused during the delay.
    assert!(matches!(
        open_throttled(&path, PASSWORD),
        Err(VaultError::TooManyAttempts(_))
    ));
    assert!(check_delay(&path).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}
