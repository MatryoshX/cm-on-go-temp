use super::*;
use crate::vault::test_support::scratch_dir;

#[test]
fn without_a_file_the_theme_follows_the_system() {
    let dir = scratch_dir("settings-missing");
    assert_eq!(load_theme(&dir.join("vault.cmv")), Theme::System);
}

#[test]
fn a_saved_theme_is_read_back_from_the_file_next_to_the_vault() {
    let dir = scratch_dir("settings-round-trip");
    fs::create_dir_all(&dir).unwrap();
    let vault = dir.join("vault.cmv");
    for theme in [Theme::Dark, Theme::Light, Theme::System] {
        save_theme(&vault, theme).unwrap();
        assert_eq!(load_theme(&vault), theme);
    }
    assert!(dir.join("vault.cmv.settings").exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_damaged_or_unknown_value_gives_the_default() {
    let dir = scratch_dir("settings-damaged");
    fs::create_dir_all(&dir).unwrap();
    let vault = dir.join("vault.cmv");
    for content in ["not json", r#"{"theme":"purple"}"#, "{}", ""] {
        fs::write(dir.join("vault.cmv.settings"), content).unwrap();
        assert_eq!(load_theme(&vault), Theme::System, "{content:?}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn saving_into_a_missing_folder_reports_an_error() {
    let dir = scratch_dir("settings-no-folder");
    assert!(save_theme(&dir.join("vault.cmv"), Theme::Dark).is_err());
}

#[test]
fn lock_on_minimize_is_off_until_chosen_and_keeps_the_theme() {
    let dir = scratch_dir("settings-minimize");
    fs::create_dir_all(&dir).unwrap();
    let vault = dir.join("vault.cmv");
    assert!(!load_lock_on_minimize(&vault));
    save_theme(&vault, Theme::Dark).unwrap();
    save_lock_on_minimize(&vault, true).unwrap();
    assert!(load_lock_on_minimize(&vault));
    assert_eq!(load_theme(&vault), Theme::Dark);
    save_theme(&vault, Theme::Light).unwrap();
    assert!(load_lock_on_minimize(&vault));
    fs::remove_dir_all(&dir).unwrap();
}
