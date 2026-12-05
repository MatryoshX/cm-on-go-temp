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
        &["passwd"],
        &["export", "copy.cmx"],
        &["ui", "--no-open"],
    ] {
        let mut args = vec!["--vault", missing];
        args.extend_from_slice(command);
        assert_rejected(&args, "vault not found");
    }
    assert_rejected(
        &["--vault", missing, "import", "missing.cmx"],
        "export file not found",
    );
}

#[test]
fn init_and_export_do_not_overwrite_existing_files() {
    let scratch = Scratch::new("no-overwrite");
    let path = scratch.path("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let before = fs::read(&path).unwrap();
    let vault_arg = path.to_str().unwrap();

    assert_rejected(&["--vault", vault_arg, "init"], "file already exists");
    assert_eq!(fs::read(&path).unwrap(), before);

    let existing = scratch.path("backup.cmx");
    fs::write(&existing, b"user's own").unwrap();
    let existing_arg = existing.to_str().unwrap();
    assert_rejected(
        &["--vault", vault_arg, "export", existing_arg],
        "file already exists",
    );
    assert_eq!(fs::read(&existing).unwrap(), b"user's own");
}
