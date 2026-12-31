// Integration tests through the `cm` binary. Commands that ask for a password cannot be tested
// here (rpassword reads from the terminal, not from stdin). What is tested: generator output,
// exit codes, and rejections that must happen BEFORE the prompt; if a prompt appears because of
// a regression, these tests will wait for typing in the terminal.

mod common;

use cm::vault;
use common::{Scratch, FAST, MASTER};
use std::fs;
use std::process::{Command, Output};

fn cm(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cm"))
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Runs `cm` and asserts it is rejected (non-zero exit code) with a message containing `message`.
fn assert_rejected(args: &[&str], message: &str) {
    let out = cm(args);
    let stderr = text(&out.stderr);
    assert!(!out.status.success(), "{args:?} should have been rejected");
    assert!(stderr.contains(message), "{args:?}: {stderr}");
}

#[test]
fn program_reports_the_version_from_cargo_toml() {
    let out = cm(&["--version"]);
    assert!(out.status.success());
    assert_eq!(
        text(&out.stdout).trim(),
        format!("cm {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn gen_prints_the_password_on_stdout_and_notes_on_stderr() {
    let out = cm(&["gen", "--length", "20", "--no-ambiguous"]);
    assert!(out.status.success());
    let stdout = text(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].chars().count(), 20);
    assert!(!lines[0].contains(['0', 'O', '1', 'l', 'I']));
    assert!(text(&out.stderr).contains("Strength"));

    let out = cm(&["pin", "--length", "6", "--count", "3"]);
    let stdout = text(&out.stdout);
    assert_eq!(stdout.lines().count(), 3);
    assert!(stdout
        .lines()
        .all(|l| l.len() == 6 && l.bytes().all(|b| b.is_ascii_digit())));
}

#[test]
fn gen_can_use_japanese_characters() {
    let out = cm(&[
        "gen",
        "--length",
        "30",
        "--no-lower",
        "--no-upper",
        "--no-digits",
        "--no-symbols",
        "--hiragana",
        "--katakana",
        "--kanji",
    ]);
    assert!(out.status.success());
    let stdout = text(&out.stdout);
    let password = stdout.trim_end();
    assert_eq!(password.chars().count(), 30);
    assert!(password.chars().all(|c| !c.is_ascii()));
    assert!(text(&out.stderr).contains("from 2278 possibilities"));
}

#[test]
fn gen_takes_a_kanji_count() {
    let out = cm(&["gen", "--length", "20", "--kanji", "--kanji-count", "3"]);
    assert!(out.status.success());
    let password = text(&out.stdout);
    let kanji = password.trim_end().chars().filter(|c| !c.is_ascii());
    assert_eq!(kanji.count(), 3);
    assert!(text(&out.stderr).contains("Kanji among them: 3"));
    assert!(!cm(&["gen", "--kanji-count", "3"]).status.success());
}

#[test]
fn nonsensical_settings_are_rejected_with_a_non_zero_exit_code() {
    assert_rejected(&["gen", "--length", "3"], "Error:");
    assert_rejected(&["gen", "--count", "0"], "--count");
    assert_rejected(&["pin", "--length", "3"], "Error:");
}

#[test]
fn vault_commands_without_a_vault_are_rejected_before_the_prompt() {
    let scratch = Scratch::new("no-vault");
    let missing = scratch.path("missing.cmv");
    let missing = missing.to_str().unwrap();
    for command in [
        &["check"][..],
        &["list"],
        &["show", "x"],
        &["search", "x"],
        &["add", "x", "--generate"],
        &["edit", "x", "--generate"],
        &["delete", "x", "--yes"],
        &["passwd"],
        &["backup", "copy.cmb"],
    ] {
        let mut args = vec!["--vault", missing];
        args.extend_from_slice(command);
        assert_rejected(&args, "vault not found");
    }
    assert_rejected(
        &["--vault", missing, "restore", "missing.cmb"],
        "backup file missing.cmb cannot be read",
    );
}

#[test]
fn passphrase_prints_five_words_and_needs_no_vault() {
    let output = Command::new(env!("CARGO_BIN_EXE_cm"))
        .arg("passphrase")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.trim().split(' ').count(), 5);
}

#[test]
fn init_and_backup_do_not_overwrite_existing_files() {
    let scratch = Scratch::new("no-overwrite");
    let path = scratch.path("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let before = fs::read(&path).unwrap();
    let vault_arg = path.to_str().unwrap();

    assert_rejected(&["--vault", vault_arg, "init"], "file already exists");
    assert_eq!(fs::read(&path).unwrap(), before);

    let existing = scratch.path("backup.cmb");
    fs::write(&existing, b"user's own").unwrap();
    let existing_arg = existing.to_str().unwrap();
    assert_rejected(
        &["--vault", vault_arg, "backup", existing_arg],
        "file already exists",
    );
    assert_eq!(fs::read(&existing).unwrap(), b"user's own");
}

#[test]
fn restore_rejects_a_file_that_is_not_a_backup_before_the_prompt() {
    let scratch = Scratch::new("restore-plain");
    let path = scratch.path("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let before = fs::read(&path).unwrap();
    let vault_arg = path.to_str().unwrap();

    // A plain copy of the vault is a valid vault file, but not a backup made by cm.
    let plain = scratch.path("plain.cmb");
    fs::write(&plain, &before).unwrap();
    assert_rejected(
        &["--vault", vault_arg, "restore", plain.to_str().unwrap()],
        "not a backup made by cm",
    );
    assert_eq!(fs::read(&path).unwrap(), before);
}

// Where a leftover lock file counts as "held" (not Windows, see instance_lock.rs), a command
// that saves must be refused before the password prompt. On Windows a lock is only held by a
// running cm; the checks in scripts\verify-cp9.ps1 cover that.
#[cfg(not(windows))]
#[test]
fn commands_that_save_are_refused_while_the_vault_is_locked() {
    let scratch = Scratch::new("locked");
    let path = scratch.path("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let backup = scratch.path("copy.cmb");
    vault::backup_to_file(&backup, &vault::open(&path, MASTER).unwrap()).unwrap();
    fs::write(scratch.path("vault.cmv.lock"), b"").unwrap();
    let vault_arg = path.to_str().unwrap();

    for command in [
        &["add", "x", "--generate"][..],
        &["edit", "x", "--generate"],
        &["delete", "x", "--yes"],
        &["passwd"],
        &["restore", backup.to_str().unwrap()],
    ] {
        let mut args = vec!["--vault", vault_arg];
        args.extend_from_slice(command);
        assert_rejected(&args, "already open");
    }
}

/// `cm install`, with the drive that "holds Windows" set to one the test folder is not on (the
/// test folder is in TEMP, which is on the system drive in Windows).
fn install(target: &std::path::Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cm"))
        .args(["install", "--yes"])
        .arg(target)
        .env("SystemDrive", "Q:")
        .output()
        .unwrap()
}

#[test]
fn install_copies_the_program_and_never_touches_the_vault() {
    let scratch = Scratch::new("cli-install");
    let usb = scratch.path("usb");
    fs::create_dir(&usb).unwrap();
    let vault = usb.join("vault").join("vault.cmv");
    fs::create_dir_all(vault.parent().unwrap()).unwrap();
    fs::write(&vault, b"vault bytes").unwrap();

    let out = install(&usb);

    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(stdout.contains("Installed and checked"), "{stdout}");
    assert!(stdout.contains("found and left untouched"), "{stdout}");
    assert_eq!(
        fs::read(usb.join("cm.exe")).unwrap(),
        fs::read(env!("CARGO_BIN_EXE_cm")).unwrap()
    );
    assert!(usb.join("README.txt").is_file());
    assert_eq!(fs::read(&vault).unwrap(), b"vault bytes");
}

#[test]
fn a_vault_at_the_old_place_stops_a_command_without_creating_another() {
    let scratch = Scratch::new("cli-old-place");
    let tools = scratch.path("tools");
    fs::create_dir(&tools).unwrap();
    let program = tools.join("cm.exe");
    fs::copy(env!("CARGO_BIN_EXE_cm"), &program).unwrap();
    let old = scratch.path("vault").join("vault.cmv");
    fs::create_dir_all(old.parent().unwrap()).unwrap();
    fs::write(&old, b"vault bytes").unwrap();

    let out = Command::new(&program).arg("init").output().unwrap();

    let stderr = text(&out.stderr);
    assert!(!out.status.success());
    assert!(
        stderr.contains("old location") && stderr.contains("--vault"),
        "{stderr}"
    );
    assert!(!tools.join("vault").exists());
    assert_eq!(fs::read(&old).unwrap(), b"vault bytes");
}

#[test]
fn install_to_a_missing_folder_is_rejected_without_writing() {
    let scratch = Scratch::new("cli-install-missing");

    let out = install(&scratch.path("missing"));

    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("does not exist"));
    assert!(!scratch.path("missing").exists());
}

#[test]
fn install_to_the_system_drive_is_rejected() {
    let out = Command::new(env!("CARGO_BIN_EXE_cm"))
        .args(["install", "--yes", r"C:\"])
        .env("SystemDrive", "C:")
        .output()
        .unwrap();

    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("holds Windows"));
}
