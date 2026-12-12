use super::*;
use crate::vault::test_support::scratch_dir;

/// A stand-in for the running program and an empty drive to install to, in one test folder.
fn setup(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root = scratch_dir(name);
    let source_dir = root.join("source");
    let drive = root.join("drive");
    fs::create_dir_all(&source_dir).unwrap();
    fs::create_dir_all(&drive).unwrap();
    let source = source_dir.join("cm.exe");
    fs::write(&source, b"program bytes").unwrap();
    (root, source, drive)
}

fn rejection(result: Result<Installed, InstallError>) -> String {
    match result {
        Err(InstallError::Rejected(message)) => message,
        other => panic!("expected a rejection, got {other:?}"),
    }
}

#[test]
fn installs_the_program_and_the_readme() {
    let (root, source, drive) = setup("install-basic");

    let done = install(&source, &drive, None).unwrap();

    assert_eq!(fs::read(drive.join("cm.exe")).unwrap(), b"program bytes");
    assert_eq!(
        fs::read_to_string(drive.join("README.txt")).unwrap(),
        README_TEXT
    );
    assert!(!done.replaced);
    assert_eq!(done.kilobytes, 1);
    assert!(!done.vault_found);
    assert!(!done.old_copy);
    assert!(done.program.ends_with("cm.exe"));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn leaves_no_temporary_files_behind() {
    let (root, source, drive) = setup("install-tmp");
    install(&source, &drive, None).unwrap();

    let mut names: Vec<_> = fs::read_dir(&drive)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["README.txt", "cm.exe"]);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_second_installation_replaces_the_first() {
    let (root, source, drive) = setup("install-twice");
    install(&source, &drive, None).unwrap();
    fs::write(&source, b"newer program").unwrap();

    let done = install(&source, &drive, None).unwrap();

    assert!(done.replaced);
    assert_eq!(fs::read(drive.join("cm.exe")).unwrap(), b"newer program");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_vault_is_never_touched_and_its_location_is_reported() {
    let (root, source, drive) = setup("install-vault");
    // The test "drive" is a folder, so its vault is beside it, as for any program that is not at
    // the root of a drive.
    let vault = root.join("vault").join("vault.cmv");
    fs::create_dir_all(vault.parent().unwrap()).unwrap();
    fs::write(&vault, b"secret vault bytes").unwrap();

    let done = install(&source, &drive, None).unwrap();

    assert_eq!(fs::read(&vault).unwrap(), b"secret vault bytes");
    assert!(done.vault_found);
    assert_eq!(done.vault, fs::canonicalize(&vault).unwrap());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_subfolder_uses_the_vault_of_its_parent_folder() {
    let (root, source, drive) = setup("install-subfolder");
    let folder = drive.join("tools");
    fs::create_dir_all(&folder).unwrap();

    let done = install(&source, &folder, None).unwrap();

    let drive = fs::canonicalize(&drive).unwrap();
    assert_eq!(done.vault, drive.join("vault").join("vault.cmv"));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn reports_a_program_left_in_the_old_bin_layout() {
    let (root, source, drive) = setup("install-old-layout");
    fs::create_dir_all(drive.join("bin")).unwrap();
    fs::write(drive.join("bin").join("cm.exe"), b"old").unwrap();

    let done = install(&source, &drive, None).unwrap();

    assert!(done.old_copy);
    assert_eq!(fs::read(drive.join("bin").join("cm.exe")).unwrap(), b"old");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn rejects_a_missing_folder_a_file_and_an_empty_target() {
    let (root, source, drive) = setup("install-bad-target");

    assert!(rejection(install(&source, &drive.join("missing"), None)).contains("does not exist"));
    assert!(rejection(install(&source, &source, None)).contains("not a folder"));
    assert!(rejection(install(&source, Path::new(""), None)).contains("drive letter"));
    assert!(!drive.join("cm.exe").exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn rejects_the_folder_the_program_runs_from() {
    let (root, source, _drive) = setup("install-same-folder");
    let own_folder = source.parent().unwrap();

    assert!(rejection(install(&source, own_folder, None)).contains("already running"));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn rejects_the_drive_that_holds_windows_before_touching_the_disk() {
    let (root, source, drive) = setup("install-system-drive");

    for target in [r"C:\", r"c:\Users\x", r"\\?\C:\x"] {
        let message = rejection(install(&source, Path::new(target), Some("C:")));
        assert!(message.contains("holds Windows"), "{target}: {message}");
    }
    // A folder on any other drive passes this check (the test folder has no drive letter on
    // Linux and is not on Q: in Windows).
    install(&source, &drive, Some("Q:")).unwrap();
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_failed_write_leaves_the_old_file_and_no_temporary_file() {
    let (root, source, drive) = setup("install-failure");
    // A folder cannot be replaced by a file, so the final rename fails after the copy is made.
    fs::create_dir(drive.join("cm.exe")).unwrap();

    let result = install(&source, &drive, None);

    assert!(matches!(result, Err(InstallError::Failed(_))), "{result:?}");
    assert!(drive.join("cm.exe").is_dir());
    assert!(!drive.join("cm.exe.tmp").exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn normalizes_what_a_person_types() {
    for typed in ["e", "E", "e:", " E:\\ ", "\"E:\"", "E:\\"] {
        assert_eq!(normalize_target(typed), Path::new("E:\\"), "{typed:?}");
    }
    assert_eq!(normalize_target(r"E:\tools"), Path::new(r"E:\tools"));
    assert_eq!(
        normalize_target(r#""E:\My Tools""#),
        Path::new(r"E:\My Tools")
    );
    assert_eq!(normalize_target("  "), Path::new(""));
}

#[test]
fn shows_paths_without_the_verbatim_prefix() {
    assert_eq!(display_path(Path::new(r"\\?\E:\cm.exe")), r"E:\cm.exe");
    assert_eq!(display_path(Path::new(r"E:\cm.exe")), r"E:\cm.exe");
}

#[test]
fn every_installed_readme_mentions_the_checks_a_person_needs() {
    assert!(README_TEXT.contains("SmartScreen"));
    assert!(README_TEXT.contains("Get-FileHash"));
}
