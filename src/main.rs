// cm - Credential Manager portabel.
// CP1: perintah `gen` (password) dan `pin` (PIN angka).
//
// Konsep Rust yang muncul di sini:
// - `mod generator;` : memasukkan file src/generator.rs sebagai modul.
// - `#[derive(...)]` : minta Rust membuatkan kode otomatis (di sini untuk membaca argumen).
// - `enum` + `match` : pilihan satu dari beberapa kemungkinan (perintah gen atau pin).

mod generator;

use clap::{Args, Parser, Subcommand};
use generator::Config;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "cm",
    version,
    about = "Credential Manager portabel",
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Buat password acak
    Gen(GenArgs),
    /// Buat PIN angka acak
    Pin(PinArgs),
}

#[derive(Args)]
struct GenArgs {
    /// Panjang password
    #[arg(short, long, default_value_t = 20)]
    length: usize,
    /// Jangan pakai huruf besar
    #[arg(long)]
    no_upper: bool,
    /// Jangan pakai huruf kecil
    #[arg(long)]
    no_lower: bool,
    /// Jangan pakai angka
    #[arg(long)]
    no_digits: bool,
    /// Jangan pakai simbol
    #[arg(long)]
    no_symbols: bool,
    /// Hindari karakter yang mudah tertukar (0 O 1 l I)
    #[arg(long)]
    no_ambiguous: bool,
    /// Tampilkan per N karakter dipisah spasi, agar mudah diketik (spasi bukan bagian password)
    #[arg(long, value_name = "N")]
    group: Option<usize>,
    /// Jumlah password yang dibuat
    #[arg(short, long, default_value_t = 1)]
    count: usize,
}

#[derive(Args)]
struct PinArgs {
    /// Jumlah digit PIN
    #[arg(short, long, default_value_t = 6)]
    length: usize,
    /// Jumlah PIN yang dibuat
    #[arg(short, long, default_value_t = 1)]
    count: usize,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let hasil = match cli.command {
        Command::Gen(args) => run_gen(&args),
        Command::Pin(args) => run_pin(&args),
    };
    match hasil {
        Ok(()) => ExitCode::SUCCESS,
        Err(pesan) => {
            eprintln!("Error: {pesan}");
            ExitCode::FAILURE
        }
    }
}

fn check_count(count: usize) -> Result<(), String> {
    if (1..=100).contains(&count) {
        Ok(())
    } else {
        Err("--count harus antara 1 dan 100".to_string())
    }
}

// Password dicetak ke stdout (bisa di-pipe); keterangan dicetak ke stderr.
fn run_gen(args: &GenArgs) -> Result<(), String> {
    check_count(args.count)?;
    if args.group == Some(0) {
        return Err("--group harus 1 atau lebih".to_string());
    }
    let cfg = Config {
        length: args.length,
        lower: !args.no_lower,
        upper: !args.no_upper,
        digits: !args.no_digits,
        symbols: !args.no_symbols,
        no_ambiguous: args.no_ambiguous,
    };

    for _ in 0..args.count {
        let password = generator::generate(&cfg)?;
        println!("{}", generator::group(&password, args.group.unwrap_or(0)));
    }

    let pool = generator::pool_size(&cfg)?;
    let bits = generator::entropy_bits(pool, args.length);
    eprintln!(
        "Kekuatan: sekitar {:.0} bit ({}) | {} karakter dari {} kemungkinan",
        bits,
        generator::strength_label(bits),
        args.length,
        pool
    );
    if args.group.is_some() {
        eprintln!("Spasi hanya pemisah tampilan, bukan bagian dari password.");
    }
    Ok(())
}

fn run_pin(args: &PinArgs) -> Result<(), String> {
    check_count(args.count)?;
    for _ in 0..args.count {
        println!("{}", generator::generate_pin(args.length)?);
    }
    let bits = generator::entropy_bits(10, args.length);
    eprintln!(
        "Kekuatan: sekitar {:.0} bit ({}). PIN hanya aman jika aplikasi membatasi percobaan salah.",
        bits,
        generator::strength_label(bits)
    );
    Ok(())
}
