// Antarmuka baris perintah `cm`: membaca perintah dari terminal lalu menjalankannya.
// CP1: `gen` (password) dan `pin` (PIN angka).
// CP2: `init` (buat vault terenkripsi) dan `check` (uji membuka vault).
// CP3: `add`, `list`, `show`, `search`, `edit`, `delete`, dan `passwd` untuk mengelola entri.
// CP4: lokasi vault bawaan mengikuti lokasi program (lihat location.rs); `--vault` menggantinya.
// CP5: `ui` menjalankan UI web lokal (lihat web/mod.rs).
//
// Konsep Rust yang muncul di sini:
// - `#[derive(...)]` : minta Rust membuatkan kode otomatis (di sini untuk membaca argumen).
// - `enum` + `match` : pilihan satu dari beberapa perintah.
// - `Option<T>` : nilai yang boleh tidak ada (opsi `--username` yang tidak diisi = tidak diubah).
// - `Vec<Entry>` : daftar entri; `Vec<&Entry>` adalah daftar "pinjaman" tanpa menyalin isinya.
// - closure `|data| { ... }` : potongan kode yang dikirim ke fungsi lain untuk dijalankan di sana.
// - `Zeroizing<String>` : password yang ditimpa nol di memori saat variabelnya dibuang.

use crate::clock;
use crate::generator::{self, Config};
use crate::location;
use crate::vault::{self, Changes, Entry, KdfParams, Vault, VaultData, MIN_MASTER_PASSWORD_CHARS};
use crate::web;
use clap::{Args, Parser, Subcommand};
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const MASTER_PROMPT: &str = "Master password: ";

#[derive(Parser)]
#[command(
    name = "cm",
    version,
    about = "Credential Manager portabel",
    arg_required_else_help = true
)]
struct Cli {
    /// Lokasi file vault (bawaan: folder vault di sebelah folder tempat cm.exe berada)
    #[arg(long, global = true, value_name = "PATH")]
    vault: Option<PathBuf>,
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
    /// Tambah entri credential baru
    Add(AddArgs),
    /// Tampilkan daftar semua entri (tanpa password)
    List,
    /// Tampilkan satu entri; password disembunyikan kecuali dengan --reveal
    Show(ShowArgs),
    /// Cari entri lewat nama, username, URL, atau catatan
    Search(SearchArgs),
    /// Ubah entri
    Edit(EditArgs),
    /// Hapus entri
    Delete(DeleteArgs),
    /// Ganti master password
    Passwd,
    /// Jalankan UI web lokal di 127.0.0.1 dan buka di browser
    Ui(UiArgs),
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

#[derive(Args)]
struct UiArgs {
    /// Jangan buka browser; alamat lengkap dicetak di terminal
    #[arg(long)]
    no_open: bool,
}

/// Cara mengisi password entri: diketik di prompt tersembunyi, atau dibuat acak.
#[derive(Args)]
struct GenerateArgs {
    /// Buat password acak (huruf, angka, simbol) alih-alih mengetiknya
    #[arg(long)]
    generate: bool,
    /// Panjang password untuk --generate
    #[arg(long, default_value_t = 20, requires = "generate")]
    length: usize,
}

#[derive(Args)]
struct AddArgs {
    /// Nama entri (unik; huruf besar/kecil diabaikan)
    name: String,
    /// Username atau email
    #[arg(short, long, default_value = "")]
    username: String,
    /// Alamat situs
    #[arg(long, default_value = "")]
    url: String,
    /// Catatan. Argumen tersimpan di riwayat shell, jadi jangan isi rahasia
    #[arg(long, default_value = "")]
    notes: String,
    #[command(flatten)]
    generate: GenerateArgs,
}

#[derive(Args)]
struct ShowArgs {
    /// Nama entri
    name: String,
    /// Tampilkan password
    #[arg(long)]
    reveal: bool,
}

#[derive(Args)]
struct SearchArgs {
    /// Teks yang dicari (huruf besar/kecil diabaikan)
    query: String,
}

#[derive(Args)]
struct EditArgs {
    /// Nama entri yang diubah
    name: String,
    /// Ganti nama entri
    #[arg(long, value_name = "NAMA_BARU")]
    rename: Option<String>,
    /// Ganti username (nilai kosong menghapusnya)
    #[arg(short, long)]
    username: Option<String>,
    /// Ganti alamat situs
    #[arg(long)]
    url: Option<String>,
    /// Ganti catatan. Argumen tersimpan di riwayat shell, jadi jangan isi rahasia
    #[arg(long)]
    notes: Option<String>,
    /// Ganti password dengan yang diketik di prompt tersembunyi
    #[arg(long, conflicts_with = "generate")]
    password: bool,
    #[command(flatten)]
    generate: GenerateArgs,
}

#[derive(Args)]
struct DeleteArgs {
    /// Nama entri yang dihapus
    name: String,
    /// Lewati pertanyaan konfirmasi
    #[arg(short, long)]
    yes: bool,
}

pub fn run() -> ExitCode {
    let cli = Cli::parse();
    // `gen` dan `pin` tidak memakai vault, jadi kegagalan menentukan lokasinya hanya
    // dilaporkan oleh perintah yang membutuhkannya.
    let vault = cli.vault.map_or_else(location::default_vault_path, Ok);
    let hasil = match cli.command {
        Command::Gen(args) => run_gen(&args),
        Command::Pin(args) => run_pin(&args),
        Command::Init(args) => vault.and_then(|path| run_init(&path, &args)),
        Command::Check => vault.and_then(|path| run_check(&path)),
        Command::Add(args) => vault.and_then(|path| run_add(&path, args)),
        Command::List => vault.and_then(|path| run_list(&path)),
        Command::Show(args) => vault.and_then(|path| run_show(&path, &args)),
        Command::Search(args) => vault.and_then(|path| run_search(&path, &args)),
        Command::Edit(args) => vault.and_then(|path| run_edit(&path, args)),
        Command::Delete(args) => vault.and_then(|path| run_delete(&path, &args)),
        Command::Passwd => vault.and_then(|path| run_passwd(&path)),
        Command::Ui(args) => vault.and_then(|path| run_ui(path, &args)),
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
        println!("{}", generator::generate_pin(args.length)?.as_str());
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

/// Meminta password baru dua kali (untuk menangkap salah ketik pada prompt tersembunyi).
fn read_new_password(label: &str, min_chars: usize) -> Result<Zeroizing<String>, String> {
    let password = read_password(&format!("{label}: "))?;
    if password.chars().count() < min_chars {
        return Err(format!("{label} minimal {min_chars} karakter"));
    }
    if *password != *read_password("Ulangi password: ")? {
        return Err("kedua password tidak sama".to_string());
    }
    Ok(password)
}

fn describe_params(params: &KdfParams) -> String {
    format!(
        "Argon2id: memori {} MiB, iterasi {}, paralel {}",
        params.memory_kib / 1024,
        params.iterations,
        params.parallelism
    )
}

/// Diperiksa sebelum meminta password, supaya tidak meminta password untuk vault yang tidak ada.
fn ensure_vault_exists(vault_path: &Path) -> Result<(), String> {
    if vault_path.exists() {
        Ok(())
    } else {
        Err(vault::VaultError::NotFound(vault_path.to_path_buf()).into())
    }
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

    let password = read_new_password("Master password baru", MIN_MASTER_PASSWORD_CHARS)?;

    // Parameter Argon2id diukur oleh program yang sedang berjalan, jadi vault yang dipakai
    // sungguhan harus dibuat oleh cm.exe hasil build release.
    if cfg!(debug_assertions) {
        eprintln!("Peringatan: ini build debug. Untuk vault sungguhan, jalankan init dengan dist\\USB\\bin\\cm.exe.");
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
    ensure_vault_exists(vault_path)?;
    let password = read_password(MASTER_PROMPT)?;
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

/// Meminta master password lalu membuka vault. Password dikembalikan untuk menyimpan lagi.
fn open_vault(vault_path: &Path, prompt: &str) -> Result<(Vault, Zeroizing<String>), String> {
    ensure_vault_exists(vault_path)?;
    let password = read_password(prompt)?;
    let vault = vault::open(vault_path, &password)?;
    Ok((vault, password))
}

/// Membuka vault, menjalankan `change` pada isinya, lalu menyimpan dan mencetak pesannya.
/// Bila `change` gagal, file vault tidak disentuh.
fn modify_vault(
    vault_path: &Path,
    change: impl FnOnce(&mut VaultData) -> Result<String, String>,
) -> Result<(), String> {
    let (mut vault, password) = open_vault(vault_path, MASTER_PROMPT)?;
    let pesan = change(&mut vault.data)?;
    vault::save(vault_path, &password, &vault)?;
    println!("{pesan}");
    Ok(())
}

/// Password entri: acak bila diminta, selain itu diketik di prompt tersembunyi.
fn choose_password(args: &GenerateArgs) -> Result<Zeroizing<String>, String> {
    if args.generate {
        generator::generate(&Config {
            length: args.length,
            lower: true,
            upper: true,
            digits: true,
            symbols: true,
            no_ambiguous: false,
        })
    } else {
        read_new_password("Password entri", 1)
    }
}

fn run_add(vault_path: &Path, args: AddArgs) -> Result<(), String> {
    let name = args.name.trim().to_string();
    modify_vault(vault_path, |data| {
        // Diperiksa sebelum prompt agar tidak meminta password untuk nama yang pasti ditolak;
        // `add` memeriksa lagi.
        data.check_name(&name, None)?;
        let password = choose_password(&args.generate)?;
        let entry = Entry::new(
            name.clone(),
            args.username,
            password,
            args.url,
            args.notes,
            clock::now_unix(),
        );
        data.add(entry)?;
        let mut pesan = format!("Entri ditambahkan: {name}");
        if args.generate.generate {
            pesan.push_str(&format!(
                "\nPassword acak {} karakter disimpan; lihat dengan: cm show \"{name}\" --reveal",
                args.generate.length
            ));
        }
        Ok(pesan)
    })
}

fn run_edit(vault_path: &Path, args: EditArgs) -> Result<(), String> {
    let changes_password = args.password || args.generate.generate;
    let changes_requested = changes_password
        || args.rename.is_some()
        || args.username.is_some()
        || args.url.is_some()
        || args.notes.is_some();
    if !changes_requested {
        return Err(
            "tidak ada yang diubah; pakai --rename, --username, --url, --notes, --password, atau --generate"
                .to_string(),
        );
    }
    modify_vault(vault_path, |data| {
        // Diperiksa sebelum prompt password; `update` memeriksa lagi.
        let index = data.position(&args.name)?;
        if let Some(new_name) = &args.rename {
            data.check_name(new_name.trim(), Some(index))?;
        }
        let password = if changes_password {
            Some(choose_password(&args.generate)?)
        } else {
            None
        };
        let changes = Changes {
            rename: args.rename,
            username: args.username,
            url: args.url,
            notes: args.notes,
            password,
        };
        let entry = data.update(&args.name, changes, clock::now_unix())?;
        Ok(format!("Entri diubah: {}", entry.name))
    })
}

/// Pertanyaan ya/tidak di terminal; hanya jawaban "ya" yang dihitung setuju.
fn confirm(question: &str) -> Result<bool, String> {
    eprint!("{question} Ketik 'ya' lalu Enter: ");
    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .map_err(|e| format!("gagal membaca jawaban: {e}"))?;
    Ok(answer.trim().eq_ignore_ascii_case("ya"))
}

fn run_delete(vault_path: &Path, args: &DeleteArgs) -> Result<(), String> {
    modify_vault(vault_path, |data| {
        let name = data.entries[data.position(&args.name)?].name.clone();
        if !args.yes && !confirm(&format!("Hapus entri '{name}' secara permanen?"))? {
            return Err("dibatalkan; tidak ada yang dihapus".to_string());
        }
        data.remove(&name)?;
        Ok(format!("Entri dihapus: {name}"))
    })
}

fn print_field(label: &str, value: &str) {
    let value = if value.is_empty() { "-" } else { value };
    println!("{label:<9}: {value}");
}

fn run_show(vault_path: &Path, args: &ShowArgs) -> Result<(), String> {
    let (vault, _) = open_vault(vault_path, MASTER_PROMPT)?;
    let entry = &vault.data.entries[vault.data.position(&args.name)?];
    print_field("Nama", &entry.name);
    print_field("Username", &entry.username);
    print_field(
        "Password",
        if args.reveal {
            &entry.password
        } else {
            "******** (tampilkan dengan --reveal)"
        },
    );
    print_field("URL", &entry.url);
    print_field("Catatan", &entry.notes);
    print_field("Dibuat", &clock::format_utc(entry.created_at));
    print_field("Diubah", &clock::format_utc(entry.updated_at));
    Ok(())
}

/// Tabel ringkas (tanpa password); urutan menurut `VaultData::search`.
fn print_entries(entries: Vec<&Entry>, none_message: &str) {
    if entries.is_empty() {
        println!("{none_message}");
        return;
    }
    let name_w = entries
        .iter()
        .map(|e| e.name.chars().count())
        .max()
        .unwrap_or(0)
        .max(4);
    let user_w = entries
        .iter()
        .map(|e| e.username.chars().count())
        .max()
        .unwrap_or(0)
        .max(8);
    // Baris tanpa URL tidak perlu spasi di ujungnya.
    let print_row = |name: &str, username: &str, url: &str| {
        let row = format!("{name:<name_w$}  {username:<user_w$}  {url}");
        println!("{}", row.trim_end());
    };
    print_row("NAMA", "USERNAME", "URL");
    for e in &entries {
        print_row(&e.name, &e.username, &e.url);
    }
    println!("{} entri", entries.len());
}

fn run_list(vault_path: &Path) -> Result<(), String> {
    let (vault, _) = open_vault(vault_path, MASTER_PROMPT)?;
    print_entries(
        vault.data.search(""),
        "Vault masih kosong. Tambah entri dengan: cm add NAMA",
    );
    Ok(())
}

fn run_search(vault_path: &Path, args: &SearchArgs) -> Result<(), String> {
    let (vault, _) = open_vault(vault_path, MASTER_PROMPT)?;
    print_entries(
        vault.data.search(&args.query),
        "Tidak ada entri yang cocok.",
    );
    Ok(())
}

fn run_passwd(vault_path: &Path) -> Result<(), String> {
    let (vault, old_password) = open_vault(vault_path, "Master password lama: ")?;
    let new_password = read_new_password("Master password baru", MIN_MASTER_PASSWORD_CHARS)?;
    if *new_password == *old_password {
        return Err("master password baru sama dengan yang lama".to_string());
    }
    vault::change_password(vault_path, &new_password, &vault)?;
    println!("Master password diganti. File .bak ikut diperbarui, jadi tidak lagi bisa dibuka dengan password lama.");
    println!(
        "Salinan vault lama yang pernah kamu simpan di tempat lain tetap memakai password lama."
    );
    Ok(())
}

/// Vault harus sudah ada; master password dimasukkan di halaman web, bukan di terminal.
fn run_ui(vault_path: PathBuf, args: &UiArgs) -> Result<(), String> {
    ensure_vault_exists(&vault_path)?;
    web::serve(vault_path, !args.no_open)
}

#[cfg(test)]
mod tests;
