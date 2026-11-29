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
