// Tes integrasi lewat biner `cm`. Perintah yang meminta password tidak bisa dites di sini
// (rpassword membaca dari terminal, bukan dari stdin). Yang dites: keluaran generator, kode
// keluar, dan penolakan yang harus terjadi SEBELUM prompt; bila prompt muncul karena regresi,
// tes ini akan menunggu ketikan di terminal.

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

/// Jalankan `cm` dan pastikan ditolak (kode keluar bukan nol) dengan pesan yang memuat `pesan`.
fn assert_rejected(args: &[&str], pesan: &str) {
    let out = cm(args);
    let stderr = text(&out.stderr);
    assert!(!out.status.success(), "{args:?} seharusnya ditolak");
    assert!(stderr.contains(pesan), "{args:?}: {stderr}");
}

#[test]
fn versi_program_1_0_0() {
    let out = cm(&["--version"]);
    assert!(out.status.success());
    assert_eq!(text(&out.stdout).trim(), "cm 1.0.0");
}

#[test]
fn gen_mencetak_password_di_stdout_dan_keterangan_di_stderr() {
    let out = cm(&["gen", "--length", "20", "--no-ambiguous"]);
    assert!(out.status.success());
    let stdout = text(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].chars().count(), 20);
    assert!(!lines[0].contains(['0', 'O', '1', 'l', 'I']));
    assert!(text(&out.stderr).contains("Kekuatan"));

    let out = cm(&["pin", "--length", "6", "--count", "3"]);
    let stdout = text(&out.stdout);
    assert_eq!(stdout.lines().count(), 3);
    assert!(stdout
        .lines()
        .all(|l| l.len() == 6 && l.bytes().all(|b| b.is_ascii_digit())));
}

#[test]
fn pengaturan_tidak_masuk_akal_ditolak_dengan_kode_keluar_bukan_nol() {
    assert_rejected(&["gen", "--length", "3"], "Error:");
    assert_rejected(&["gen", "--count", "0"], "--count");
    assert_rejected(&["pin", "--length", "3"], "Error:");
}

#[test]
fn perintah_vault_tanpa_vault_ditolak_sebelum_prompt() {
    let scratch = Scratch::new("tanpa-vault");
    let missing = scratch.path("tidak-ada.cmv");
    let missing = missing.to_str().unwrap();
    for command in [
        &["check"][..],
        &["list"],
        &["show", "x"],
        &["search", "x"],
        &["passwd"],
        &["export", "salinan.cmx"],
        &["ui", "--no-open"],
    ] {
        let mut args = vec!["--vault", missing];
        args.extend_from_slice(command);
        assert_rejected(&args, "vault tidak ditemukan");
    }
    assert_rejected(
        &["--vault", missing, "import", "tidak-ada.cmx"],
        "file export tidak ditemukan",
    );
}

#[test]
fn init_dan_export_tidak_menimpa_file_yang_ada() {
    let scratch = Scratch::new("tidak-menimpa");
    let path = scratch.path("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let before = fs::read(&path).unwrap();
    let vault_arg = path.to_str().unwrap();

    assert_rejected(&["--vault", vault_arg, "init"], "file sudah ada");
    assert_eq!(fs::read(&path).unwrap(), before);

    let existing = scratch.path("cadangan.cmx");
    fs::write(&existing, b"milik pengguna").unwrap();
    let existing_arg = existing.to_str().unwrap();
    assert_rejected(
        &["--vault", vault_arg, "export", existing_arg],
        "file sudah ada",
    );
    assert_eq!(fs::read(&existing).unwrap(), b"milik pengguna");
}
