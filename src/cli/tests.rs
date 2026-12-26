use super::*;
use clap::CommandFactory;

fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
    Cli::try_parse_from(std::iter::once("cm").chain(args.iter().copied()))
}

#[test]
fn command_definitions_are_valid() {
    Cli::command().debug_assert();
}

#[test]
fn password_cannot_be_passed_as_an_argument() {
    // `--password` is only a "ask me at a prompt" flag; a value after it is rejected.
    assert!(parse(&["edit", "bank", "--password", "secret"]).is_err());
    assert!(parse(&["add", "bank", "--password", "secret"]).is_err());
}

#[test]
fn generate_and_password_conflict() {
    assert!(parse(&["edit", "bank", "--password", "--generate"]).is_err());
}

#[test]
fn length_only_with_generate() {
    assert!(parse(&["add", "bank", "--length", "12"]).is_err());
    assert!(parse(&["add", "bank", "--generate", "--length", "12"]).is_ok());
}

#[test]
fn edit_without_changes_is_rejected_before_asking_for_a_password() {
    let Ok(Cli {
        command: Command::Edit(args),
        ..
    }) = parse(&["edit", "bank"])
    else {
        panic!("the edit command could not be parsed");
    };
    let message = run_edit(Path::new("missing.cmv"), args).unwrap_err();
    assert!(message.contains("nothing to change"));
}

#[test]
fn default_vault_is_empty_and_can_be_overridden_before_or_after_the_command() {
    assert!(parse(&["list"]).unwrap().vault.is_none());
    let expected = Some(PathBuf::from("a.cmv"));
    assert_eq!(
        parse(&["--vault", "a.cmv", "list"]).unwrap().vault,
        expected
    );
    assert_eq!(
        parse(&["list", "--vault", "a.cmv"]).unwrap().vault,
        expected
    );
}

#[test]
fn ui_window_options() {
    let Ok(Cli {
        command: Command::Ui(args),
        ..
    }) = parse(&["ui", "--clean-profile"])
    else {
        panic!("the ui command could not be parsed");
    };
    assert!(args.clean_profile && !args.no_open);
    // A clean profile only exists for an opened window.
    assert!(parse(&["ui", "--clean-profile", "--no-open"]).is_err());
    assert!(parse(&["ui", "--browser-profile"]).is_ok());
    assert!(parse(&["ui", "--browser-profile", "--clean-profile"]).is_err());
    assert!(parse(&["ui", "--no-open"]).is_ok());
}

#[test]
fn modifying_commands_check_that_the_vault_exists_before_locking_or_asking() {
    let scratch = std::env::temp_dir().join(format!("cm-cli-{}-missing", std::process::id()));
    let missing = scratch.join("vault.cmv");
    let message = run_passwd(&missing).unwrap_err();
    assert!(message.contains("vault not found"));
    // Nothing was created next to a vault that does not exist (no lock file, no folder).
    assert!(!scratch.exists());
}

#[test]
fn show_allows_only_one_way_to_display_the_password() {
    assert!(parse(&["show", "bank", "--reveal", "--copy"]).is_err());
    assert!(parse(&["show", "bank", "--reveal", "--qr"]).is_err());
    assert!(parse(&["show", "bank", "--copy", "--qr"]).is_err());
    for flag in ["--reveal", "--copy", "--qr"] {
        assert!(parse(&["show", "bank", flag]).is_ok(), "{flag}");
    }
}

#[test]
fn show_group_only_with_reveal_and_timeout_is_limited() {
    assert!(parse(&["show", "bank", "--group", "4"]).is_err());
    assert!(parse(&["show", "bank", "--reveal", "--group", "4"]).is_ok());
    assert!(parse(&["show", "bank", "--qr", "--timeout", "4"]).is_err());
    assert!(parse(&["show", "bank", "--qr", "--timeout", "301"]).is_err());
    assert!(parse(&["show", "bank", "--qr", "--timeout", "60"]).is_ok());
}

#[test]
fn timeout_without_a_display_mode_is_rejected_before_asking_for_a_password() {
    let Ok(Cli {
        command: Command::Show(args),
        ..
    }) = parse(&["show", "bank", "--timeout", "10"])
    else {
        panic!("the show command could not be parsed");
    };
    let message = run_show(Path::new("missing.cmv"), &args).unwrap_err();
    assert!(message.contains("--timeout only works with"));
}

#[test]
fn ui_idle_and_clipboard_limits_have_defaults_and_ranges() {
    let Ok(Cli {
        command: Command::Ui(args),
        ..
    }) = parse(&["ui"])
    else {
        panic!("the ui command could not be parsed");
    };
    assert_eq!(
        (args.timeouts.idle_minutes, args.timeouts.clear_seconds),
        (5, 20)
    );
    assert!(parse(&["ui", "--idle-minutes", "0"]).is_err());
    assert!(parse(&["ui", "--idle-minutes", "121"]).is_err());
    assert!(parse(&["ui", "--clear-seconds", "4"]).is_err());
    assert!(parse(&["ui", "--idle-minutes", "10", "--clear-seconds", "30"]).is_ok());
}

#[test]
fn backup_and_restore_parse_and_reject_a_missing_file_before_prompting() {
    assert!(parse(&["backup", "backup.cmb"]).is_ok());
    assert!(parse(&["backup"]).is_err());
    assert!(parse(&["restore", "backup.cmb", "--yes"]).is_ok());
    assert!(parse(&["export", "backup.cmx"]).is_err());

    let Ok(Cli {
        command: Command::Restore(args),
        ..
    }) = parse(&["restore", "missing.cmb"])
    else {
        panic!("the restore command could not be parsed");
    };
    let message = run_restore(Path::new("missing.cmv"), &args).unwrap_err();
    assert!(message.contains("backup file missing.cmb cannot be read"));
}

#[test]
fn entry_count_label() {
    assert_eq!(count_label(0), "0 entries");
    assert_eq!(count_label(1), "1 entry");
    assert_eq!(count_label(2), "2 entries");
}

#[test]
fn service_options_are_accepted() {
    assert!(parse(&["add", "work", "--service", "GitHub", "--generate"]).is_ok());
    assert!(parse(&["edit", "work", "--service", ""]).is_ok());
    // PowerShell 5.1 drops an empty argument, so the documented way to remove a service is `--service=`.
    let Command::Edit(args) = parse(&["edit", "work", "--service="]).unwrap().command else {
        panic!("not an edit command");
    };
    assert_eq!(args.service.as_deref(), Some(""));
    assert!(parse(&["list", "--service", "GitHub"]).is_ok());
    assert!(parse(&["list"]).is_ok());
}

#[test]
fn the_secret_key_options_combine_only_in_sensible_ways() {
    // No password at all needs a secret key to take its place, and is not a generated one.
    assert!(parse(&["add", "wa", "--secret-key", "--no-password"]).is_ok());
    assert!(parse(&["add", "wa", "--no-password"]).is_err());
    assert!(parse(&["add", "wa", "--secret-key", "--no-password", "--generate"]).is_err());
    // Replacing and removing the key at once makes no sense.
    assert!(parse(&["edit", "wa", "--secret-key"]).is_ok());
    assert!(parse(&["edit", "wa", "--clear-secret-key"]).is_ok());
    assert!(parse(&["edit", "wa", "--secret-key", "--clear-secret-key"]).is_err());
    // A secret key is never an argument, only a prompt.
    assert!(parse(&["add", "wa", "--secret-key", "abcd"]).is_err());
}

#[test]
fn show_secret_key_needs_a_display_mode_and_is_refused_before_the_prompt() {
    let Ok(Cli {
        command: Command::Show(args),
        ..
    }) = parse(&["show", "wa", "--secret-key"])
    else {
        panic!("the show command could not be parsed");
    };
    let message = run_show(Path::new("missing.cmv"), &args).unwrap_err();
    assert!(message.contains("--pin and --secret-key only work with"));
    assert!(parse(&["show", "wa", "--secret-key", "--reveal", "--group", "4"]).is_ok());
}

#[test]
fn the_pin_and_clear_options_combine_only_in_sensible_ways() {
    assert!(parse(&["add", "atm", "--pin", "--no-password"]).is_ok());
    assert!(parse(&["add", "atm", "--email", "budi@example.com"]).is_ok());
    assert!(parse(&["edit", "atm", "--pin", "--clear-password"]).is_ok());
    assert!(parse(&["edit", "atm", "--pin", "--clear-pin"]).is_err());
    assert!(parse(&["edit", "atm", "--password", "--clear-password"]).is_err());
    assert!(parse(&["show", "atm", "--pin", "--secret-key", "--copy"]).is_err());
    // A PIN is never an argument, only a prompt.
    assert!(parse(&["add", "atm", "--pin", "4821"]).is_err());
}
