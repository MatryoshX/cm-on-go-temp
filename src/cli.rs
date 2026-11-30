// Antarmuka baris perintah `cm`: membaca perintah dari terminal lalu menjalankannya.
// CP1: `gen` (password) dan `pin` (PIN angka).
// CP2: `init` (buat vault terenkripsi) dan `check` (uji membuka vault).
// CP3: `add`, `list`, `show`, `search`, `edit`, `delete`, dan `passwd` untuk mengelola entri.
// CP4: lokasi vault bawaan mengikuti lokasi program (lihat location.rs); `--vault` menggantinya.
// CP5: `ui` menjalankan UI web lokal (lihat web/mod.rs).
// CP6: `show` bisa menyalin ke clipboard (--copy), menampilkan QR (--qr) dan membersihkan layar
//      otomatis; `export` dan `import` untuk salinan terenkripsi; jeda setelah password salah.
//
// Konsep Rust yang muncul di sini:
// - `#[derive(...)]` : minta Rust membuatkan kode otomatis (di sini untuk membaca argumen).
// - `enum` + `match` : pilihan satu dari beberapa perintah.
// - `Option<T>` : nilai yang boleh tidak ada (opsi `--username` yang tidak diisi = tidak diubah).
// - `Vec<Entry>` : daftar entri; `Vec<&Entry>` adalah daftar "pinjaman" tanpa menyalin isinya.
// - closure `|data| { ... }` : potongan kode yang dikirim ke fungsi lain untuk dijalankan di sana.
// - `Zeroizing<String>` : password yang ditimpa nol di memori saat variabelnya dibuang.

use crate::clipboard::Clipboard;
use crate::clock;
use crate::generator::{self, Config};
use crate::location;
use crate::qr;
use crate::vault::{self, Changes, Entry, KdfParams, Vault, VaultData, MIN_MASTER_PASSWORD_CHARS};
use crate::web;
use clap::{Args, Parser, Subcommand};
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const MASTER_PROMPT: &str = "Master password: ";

// Lama bawaan (detik) sebelum password hilang dari layar atau clipboard; `show --timeout` mengubahnya.
const REVEAL_SECONDS: u64 = 15;
const QR_SECONDS: u64 = 30;
const COPY_SECONDS: u64 = 20;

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
    /// Tampilkan satu entri; password disembunyikan kecuali dengan --reveal, --copy, atau --qr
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
    /// Simpan salinan terenkripsi vault ke file lain (dengan password export tersendiri)
    Export(ExportArgs),
    /// Gabungkan entri dari file export ke vault
    Import(ImportArgs),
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
    /// Menit tanpa aktivitas sebelum vault dikunci dan server dihentikan
    #[arg(long, value_name = "MENIT", default_value_t = 5, value_parser = clap::value_parser!(u64).range(1..=120))]
    idle_minutes: u64,
    /// Detik sebelum password yang disalin dibersihkan dari clipboard
    #[arg(long, value_name = "DETIK", default_value_t = 20, value_parser = clap::value_parser!(u64).range(5..=300))]
    clear_seconds: u64,
}

#[derive(Args)]
struct ExportArgs {
    /// File tujuan, misalnya cadangan.cmx (tidak menimpa file yang sudah ada)
    file: PathBuf,
}

#[derive(Args)]
struct ImportArgs {
    /// File export yang dibaca
    file: PathBuf,
    /// Ganti entri yang namanya sudah ada (bawaan: dilewati)
    #[arg(long)]
    replace: bool,
    /// Lewati pertanyaan konfirmasi
    #[arg(short, long)]
    yes: bool,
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
    /// Tampilkan password sementara, lalu bersihkan layar
    #[arg(long, conflicts_with_all = ["copy", "qr"])]
    reveal: bool,
    /// Salin password ke clipboard, lalu kosongkan otomatis
    #[arg(long, conflicts_with = "qr")]
    copy: bool,
    /// Tampilkan password sebagai QR code (untuk kamera HP), lalu bersihkan layar
    #[arg(long)]
    qr: bool,
    /// Dengan --reveal: tampilkan per N karakter dipisah spasi (spasi bukan bagian password)
    #[arg(long, value_name = "N", requires = "reveal")]
    group: Option<usize>,
    /// Lama (detik) sebelum layar atau clipboard dibersihkan
    #[arg(long, value_name = "DETIK", value_parser = clap::value_parser!(u64).range(5..=300))]
    timeout: Option<u64>,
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
        Command::Export(args) => vault.and_then(|path| run_export(&path, &args)),
        Command::Import(args) => vault.and_then(|path| run_import(&path, &args)),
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

/// Memeriksa vault ada dan tidak sedang dalam jeda, baru meminta master password. Semuanya
/// sebelum prompt, supaya tidak meminta password yang pasti ditolak.
fn ask_master(vault_path: &Path, prompt: &str) -> Result<Zeroizing<String>, String> {
    ensure_vault_exists(vault_path)?;
    vault::check_delay(vault_path)?;
    read_password(prompt)
}

fn run_check(vault_path: &Path) -> Result<(), String> {
    let password = ask_master(vault_path, MASTER_PROMPT)?;
    let mulai = Instant::now();
    let opened = vault::open_throttled(vault_path, &password)?;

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
    let password = ask_master(vault_path, prompt)?;
    let vault = vault::open_throttled(vault_path, &password)?;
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
    if args.timeout.is_some() && !(args.reveal || args.copy || args.qr) {
        return Err("--timeout hanya bersama --reveal, --copy, atau --qr".to_string());
    }
    if args.group == Some(0) {
        return Err("--group harus 1 atau lebih".to_string());
    }
    let (vault, _) = open_vault(vault_path, MASTER_PROMPT)?;
    let entry = &vault.data.entries[vault.data.position(&args.name)?];
    let password_line = Zeroizing::new(if args.reveal {
        generator::group(&entry.password, args.group.unwrap_or(0))
    } else {
        "******** (tampilkan dengan --reveal, --copy, atau --qr)".to_string()
    });
    print_field("Nama", &entry.name);
    print_field("Username", &entry.username);
    print_field("Password", &password_line);
    print_field("URL", &entry.url);
    print_field("Catatan", &entry.notes);
    print_field("Dibuat", &clock::format_utc(entry.created_at));
    print_field("Diubah", &clock::format_utc(entry.updated_at));

    // Sisa perintah menunggu beberapa detik; tidak perlu menahan seluruh vault di memori.
    let secret = Zeroizing::new(entry.password.clone());
    drop(vault);
    let seconds = |default| args.timeout.unwrap_or(default);
    if args.reveal {
        clear_screen_after(seconds(REVEAL_SECONDS));
    }
    if args.copy {
        copy_for_a_while(&secret, seconds(COPY_SECONDS))?;
    }
    if args.qr {
        println!("{}", qr::terminal(&secret)?.as_str());
        eprintln!("Pindai dengan kamera HP (gambar untuk terminal gelap; hasilnya password saja).");
        clear_screen_after(seconds(QR_SECONDS));
    }
    Ok(())
}

/// Bila keluaran berupa terminal: menunggu `seconds` lalu membersihkan layar, supaya password
/// atau QR tidak tertinggal. Bila keluaran dialihkan (pipe/file) tidak ada yang ditunggu.
fn clear_screen_after(seconds: u64) {
    if !io::stdout().is_terminal() {
        return;
    }
    eprintln!("Layar dibersihkan dalam {seconds} detik (Ctrl+C membatalkan pembersihan).");
    thread::sleep(Duration::from_secs(seconds));
    // Nama lengkap karena `Command` di file ini adalah daftar perintah cm.
    let mut clear = if cfg!(windows) {
        let mut cls = std::process::Command::new("cmd");
        cls.args(["/C", "cls"]);
        cls
    } else {
        std::process::Command::new("clear")
    };
    if !clear.status().is_ok_and(|status| status.success()) {
        eprintln!("Peringatan: layar tidak bisa dibersihkan otomatis; bersihkan sendiri (cls).");
    }
}

/// Menyalin ke clipboard lalu menunggu di sini, karena clipboard hanya bisa dibersihkan selama
/// program masih berjalan. Isinya dibiarkan bila sudah diganti pengguna.
fn copy_for_a_while(password: &str, seconds: u64) -> Result<(), String> {
    let mut clipboard = Clipboard::system(Duration::from_secs(seconds));
    clipboard.copy(password, Instant::now())?;
    eprintln!(
        "Password disalin. Jangan tutup jendela ini: clipboard dibersihkan dalam {seconds} detik (Ctrl+C membatalkan pembersihan)."
    );
    thread::sleep(Duration::from_secs(seconds));
    if clipboard.clear_now()? {
        println!("Clipboard dibersihkan.");
    } else {
        println!("Clipboard sudah berisi hal lain; tidak disentuh.");
    }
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
    let options = web::Options {
        open_browser: !args.no_open,
        idle: Duration::from_secs(args.idle_minutes * 60),
        clear_after: Duration::from_secs(args.clear_seconds),
    };
    web::serve(vault_path, &options)
}

fn run_export(vault_path: &Path, args: &ExportArgs) -> Result<(), String> {
    ensure_vault_exists(vault_path)?;
    // Diperiksa sebelum prompt; `vault::export` memeriksa lagi sebagai pengaman terakhir.
    if args.file.exists() {
        return Err(vault::VaultError::AlreadyExists(args.file.clone()).into());
    }
    let (vault, master) = open_vault(vault_path, MASTER_PROMPT)?;
    let export_password = read_new_password("Password export", MIN_MASTER_PASSWORD_CHARS)?;
    if *export_password == *master {
        return Err("password export harus berbeda dari master password".to_string());
    }
    vault::export(&args.file, &export_password, &vault)?;

    // Verifikasi: file tadi harus bisa dibuka lagi dengan password export dan sama banyak isinya.
    let copy = vault::open(&args.file, &export_password)?;
    let count = vault.data.entries.len();
    if copy.data.entries.len() != count {
        return Err("verifikasi export gagal: jumlah entri berbeda; jangan dipakai".to_string());
    }
    println!(
        "Export dibuat dan diverifikasi: {} ({count} entri)",
        args.file.display()
    );
    println!("  {}", describe_params(&copy.params));
    println!("File ini memuat SEMUA password. Simpan terpisah dari vault.");
    println!("Jika password export terlupa, file ini tidak bisa dibuka.");
    Ok(())
}

fn run_import(vault_path: &Path, args: &ImportArgs) -> Result<(), String> {
    if !args.file.exists() {
        return Err(format!(
            "file export tidak ditemukan: {}",
            args.file.display()
        ));
    }
    modify_vault(vault_path, |data| {
        let export_password = read_password("Password export: ")?;
        let mut imported = vault::open(&args.file, &export_password).map_err(|e| match e {
            vault::VaultError::WrongPasswordOrCorrupt => {
                "password export salah, atau file export rusak/diubah".to_string()
            }
            other => other.to_string(),
        })?;
        let incoming = std::mem::take(&mut imported.data.entries);
        let conflicts = incoming
            .iter()
            .filter(|e| data.position(&e.name).is_ok())
            .count();
        let fate = if args.replace { "diganti" } else { "dilewati" };
        eprintln!(
            "File export valid: {} entri ({} baru, {conflicts} bentrok nama akan {fate}).",
            incoming.len(),
            incoming.len() - conflicts
        );
        if !args.yes && !confirm("Gabungkan ke vault?")? {
            return Err("dibatalkan; vault tidak diubah".to_string());
        }
        let report = data.merge(incoming, args.replace);
        Ok(format!(
            "Import selesai: {} ditambah, {} diganti, {} dilewati.",
            report.added, report.replaced, report.skipped
        ))
    })
}

#[cfg(test)]
mod tests;
