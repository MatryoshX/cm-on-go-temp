use super::*;
use clap::CommandFactory;

fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
    Cli::try_parse_from(std::iter::once("cm").chain(args.iter().copied()))
}

#[test]
fn definisi_perintah_valid() {
    Cli::command().debug_assert();
}

#[test]
fn password_tidak_bisa_dikirim_lewat_argumen() {
    // `--password` hanya penanda "minta prompt"; nilai di belakangnya ditolak.
    assert!(parse(&["edit", "bank", "--password", "rahasia"]).is_err());
    assert!(parse(&["add", "bank", "--password", "rahasia"]).is_err());
}

#[test]
fn generate_dan_password_saling_bertentangan() {
    assert!(parse(&["edit", "bank", "--password", "--generate"]).is_err());
}

#[test]
fn length_hanya_bersama_generate() {
    assert!(parse(&["add", "bank", "--length", "12"]).is_err());
    assert!(parse(&["add", "bank", "--generate", "--length", "12"]).is_ok());
}

#[test]
fn edit_tanpa_perubahan_ditolak_sebelum_meminta_password() {
    let Ok(Cli {
        command: Command::Edit(args),
        ..
    }) = parse(&["edit", "bank"])
    else {
        panic!("perintah edit tidak terbaca");
    };
    let pesan = run_edit(Path::new("tidak-ada.cmv"), args).unwrap_err();
    assert!(pesan.contains("tidak ada yang diubah"));
}

#[test]
fn vault_bawaan_kosong_dan_bisa_diganti_sebelum_atau_sesudah_perintah() {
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
fn ui_tanpa_vault_ditolak_sebelum_server_dimulai() {
    let Ok(Cli {
        command: Command::Ui(args),
        ..
    }) = parse(&["ui", "--no-open"])
    else {
        panic!("perintah ui tidak terbaca");
    };
    assert!(args.no_open);
    let pesan = run_ui(PathBuf::from("tidak-ada.cmv"), &args).unwrap_err();
    assert!(pesan.contains("vault tidak ditemukan"));
}

#[test]
fn show_hanya_satu_cara_menampilkan_password() {
    assert!(parse(&["show", "bank", "--reveal", "--copy"]).is_err());
    assert!(parse(&["show", "bank", "--reveal", "--qr"]).is_err());
    assert!(parse(&["show", "bank", "--copy", "--qr"]).is_err());
    for flag in ["--reveal", "--copy", "--qr"] {
        assert!(parse(&["show", "bank", flag]).is_ok(), "{flag}");
    }
}

#[test]
fn show_group_hanya_bersama_reveal_dan_timeout_dibatasi() {
    assert!(parse(&["show", "bank", "--group", "4"]).is_err());
    assert!(parse(&["show", "bank", "--reveal", "--group", "4"]).is_ok());
    assert!(parse(&["show", "bank", "--qr", "--timeout", "4"]).is_err());
    assert!(parse(&["show", "bank", "--qr", "--timeout", "301"]).is_err());
    assert!(parse(&["show", "bank", "--qr", "--timeout", "60"]).is_ok());
}

#[test]
fn timeout_tanpa_cara_menampilkan_ditolak_sebelum_meminta_password() {
    let Ok(Cli {
        command: Command::Show(args),
        ..
    }) = parse(&["show", "bank", "--timeout", "10"])
    else {
        panic!("perintah show tidak terbaca");
    };
    let pesan = run_show(Path::new("tidak-ada.cmv"), &args).unwrap_err();
    assert!(pesan.contains("--timeout hanya bersama"));
}

#[test]
fn ui_batas_idle_dan_clipboard_punya_bawaan_dan_rentang() {
    let Ok(Cli {
        command: Command::Ui(args),
        ..
    }) = parse(&["ui"])
    else {
        panic!("perintah ui tidak terbaca");
    };
    assert_eq!((args.idle_minutes, args.clear_seconds), (5, 20));
    assert!(parse(&["ui", "--idle-minutes", "0"]).is_err());
    assert!(parse(&["ui", "--idle-minutes", "121"]).is_err());
    assert!(parse(&["ui", "--clear-seconds", "4"]).is_err());
    assert!(parse(&["ui", "--idle-minutes", "10", "--clear-seconds", "30"]).is_ok());
}

#[test]
fn export_dan_import_diparse_dan_ditolak_sebelum_prompt_bila_file_salah() {
    assert!(parse(&["export", "cadangan.cmx"]).is_ok());
    assert!(parse(&["export"]).is_err());
    assert!(parse(&["import", "cadangan.cmx", "--replace", "--yes"]).is_ok());

    let Ok(Cli {
        command: Command::Import(args),
        ..
    }) = parse(&["import", "tidak-ada.cmx"])
    else {
        panic!("perintah import tidak terbaca");
    };
    let pesan = run_import(Path::new("tidak-ada.cmv"), &args).unwrap_err();
    assert!(pesan.contains("file export tidak ditemukan"));
}
