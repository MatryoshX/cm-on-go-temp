// cm - Credential Manager portabel.
// CP1: perintah `gen` (password) dan `pin` (PIN angka).
// CP2: perintah `init` (buat vault terenkripsi) dan `check` (uji membuka vault).
//
// Konsep Rust yang muncul di sini:
// - `mod generator;` : memasukkan file src/generator.rs sebagai modul.
// - `#[derive(...)]` : minta Rust membuatkan kode otomatis (di sini untuk membaca argumen).
// - `enum` + `match` : pilihan satu dari beberapa kemungkinan (perintah gen, pin, init, check).
// - `Zeroizing<String>` : password yang ditimpa nol di memori saat variabelnya dibuang.

mod clock;
mod generator;
mod vault;

use clap::{Args, Parser, Subcommand};
use generator::Config;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};
use vault::KdfParams;
use zeroize::Zeroizing;

// Sementara relatif terhadap folder tempat perintah dijalankan.
// CP4 mengubahnya menjadi relatif terhadap lokasi cm.exe.
const DEFAULT_VAULT: &str = "vault/vault.cmv";
const MIN_MASTER_PASSWORD_CHARS: usize = 12;

#[derive(Parser)]
#[command(
    name = "cm",
    version,
    about = "Credential Manager portabel",
    arg_required_else_help = true
)]
struct Cli {
    /// Lokasi file vault
    #[arg(long, global = true, value_name = "PATH", default_value = DEFAULT_VAULT)]
    vault: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Buat password acak
    Gen(GenArgs),
    /// Buat PIN angka acak
    Pin(PinArgs),
    /// Buat vault terenkripsi baru (meminta master password)
    Init(InitArgs),
    /// Uji membuka vault dengan master password
    Check,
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

#[derive(Args)]
struct InitArgs {
    /// Target lama membuka vault (milidetik); dipakai untuk mengukur parameter Argon2id
    #[arg(long, value_name = "MS", default_value_t = 1000)]
    target_ms: u64,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let hasil = match cli.command {
        Command::Gen(args) => run_gen(&args),
        Command::Pin(args) => run_pin(&args),
        Command::Init(args) => run_init(&cli.vault, &args),
        Command::Check => run_check(&cli.vault),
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

fn read_password(prompt: &str) -> Result<Zeroizing<String>, String> {
    rpassword::prompt_password(prompt)
        .map(Zeroizing::new)
        .map_err(|e| format!("gagal membaca password: {e}"))
}

fn describe_params(params: &KdfParams) -> String {
    format!(
        "Argon2id: memori {} MiB, iterasi {}, paralel {}",
        params.memory_kib / 1024,
        params.iterations,
        params.parallelism
    )
}

fn run_init(vault_path: &Path, args: &InitArgs) -> Result<(), String> {
    if !(200..=10_000).contains(&args.target_ms) {
        return Err("--target-ms harus antara 200 dan 10000".to_string());
    }
    // Periksa lebih dulu agar tidak meminta password untuk vault yang tidak akan dibuat.
    // `vault::create` memeriksa lagi sebagai pengaman terakhir.
    if vault_path.exists() {
        return Err(vault::VaultError::AlreadyExists(vault_path.to_path_buf()).into());
    }

    let password = read_password("Master password baru: ")?;
    if password.chars().count() < MIN_MASTER_PASSWORD_CHARS {
        return Err(format!(
            "master password minimal {MIN_MASTER_PASSWORD_CHARS} karakter"
        ));
    }
    if *password != *read_password("Ulangi master password: ")? {
        return Err("kedua password tidak sama".to_string());
    }

    eprintln!("Mengukur kecepatan komputer ini (beberapa detik)...");
    let params = vault::calibrate(Duration::from_millis(args.target_ms))?;
    let mulai = Instant::now();
    vault::create(vault_path, &password, params)?;

    println!("Vault dibuat: {}", vault_path.display());
    println!("  {}", describe_params(&params));
    println!(
        "  Waktu membuat kunci: {:.2} detik",
        mulai.elapsed().as_secs_f64()
    );
    println!("Jika master password terlupa, isi vault tidak bisa dipulihkan.");
    Ok(())
}

fn run_check(vault_path: &Path) -> Result<(), String> {
    // Periksa file lebih dulu agar tidak meminta password untuk vault yang tidak ada.
    if !vault_path.exists() {
        return Err(vault::VaultError::NotFound(vault_path.to_path_buf()).into());
    }
    let password = read_password("Master password: ")?;
    let mulai = Instant::now();
    let opened = vault::open(vault_path, &password)?;

    println!("Vault valid: {}", vault_path.display());
    println!("  Format: versi {}", vault::FORMAT_VERSION);
    println!("  Dibuat: {}", clock::format_utc(opened.data.created_at));
    println!("  {}", describe_params(&opened.params));
    println!(
        "  Waktu membuka: {:.2} detik",
        mulai.elapsed().as_secs_f64()
    );
    Ok(())
}
