// The `cm` command-line interface: reads commands from the terminal and runs them.
// CP1: `gen` (password) and `pin` (numeric PIN).
// CP2: `init` (create an encrypted vault) and `check` (test opening the vault).
// CP3: `add`, `list`, `show`, `search`, `edit`, `delete`, and `passwd` for managing entries.
// CP4: the default vault location follows the program's location (see location.rs); `--vault`
//      overrides it.
// CP6: `show` can copy to the clipboard (--copy), show a QR (--qr), and clear the screen
//      automatically; a delay after wrong passwords.
// CP8: a version 1 vault is upgraded to format version 2 by the first command that saves it;
//      the command prints a notice.
// CP9: `cm` without arguments (a double-click) starts the application window without a console;
//      commands that save to the vault take the instance lock (see instance_lock.rs).
// CP11: entries have an optional service (`add --service`, `edit --service`, `list --service`).
// CP13.1: `backup` and `restore` replace `export` and `import` (see vault/backup.rs).
// CP13.2: `install` copies the program to a USB drive (see install.rs).
// CP30: `gui` opens the native window (see gui/mod.rs).
// CP36: a double-click opens the native window; `ui` and the web UI are gone.
// CP24: entries have an email and a PIN (`--email`, `--pin`, `show --pin`); `edit` can remove
//       each secret.
//
// Rust concepts that appear here:
// - `#[derive(...)]` : asks Rust to generate code automatically (here for reading arguments).
// - `enum` + `match` : a choice of one out of several commands.
// - `Option<T>` : a value that may be absent (a `--username` option not given = not changed).
// - `Vec<Entry>` : a list of entries; `Vec<&Entry>` is a list of "borrows" without copying.
// - closure `|data| { ... }` : a piece of code passed to another function to run there.
// - `Zeroizing<String>` : a password that is overwritten with zeros in memory when dropped.

use crate::clipboard::Clipboard;
use crate::clock;
use crate::generator::{self, Config};
use crate::gui;
use crate::install::{self, Installed};
use crate::instance_lock::InstanceLock;
use crate::location::{self, Location};
use crate::master_password;
use crate::qr;
use crate::shell;
use crate::vault::{self, Changes, Entry, KdfParams, Vault, VaultData};
use clap::{Args, Parser, Subcommand};
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const MASTER_PROMPT: &str = "Master password: ";
// A secret key shown with --reveal is grouped by this many characters unless --group says otherwise.
const KEY_GROUP: usize = 4;

// Default time (seconds) before a password disappears from the screen or clipboard;
// `show --timeout` changes it.
const REVEAL_SECONDS: u64 = 15;
const QR_SECONDS: u64 = 30;
const COPY_SECONDS: u64 = 20;

// A double-click that fails closes its console window with the program; this keeps the error
// readable for a moment.
const ERROR_PAUSE: Duration = Duration::from_secs(3);

#[derive(Parser)]
#[command(
    name = "cm",
    version,
    about = "Portable credential manager (run without arguments to open the application window)",
    arg_required_else_help = true
)]
struct Cli {
    /// Location of the vault file (default: the vault folder next to cm.exe, or next to its bin folder)
    #[arg(long, global = true, value_name = "PATH")]
    vault: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Generate a random password
    Gen(GenArgs),
    /// Generate a random numeric PIN
    Pin(PinArgs),
    /// Suggest a master password made of random words
    Passphrase,
    /// Create a new encrypted vault (asks for a master password)
    Init(InitArgs),
    /// Test opening the vault with the master password
    Check,
    /// Add a new credential entry
    Add(AddArgs),
    /// List all entries (without passwords), or only those of one service
    List(ListArgs),
    /// Show one entry; the password stays hidden unless --reveal, --copy, or --qr is used
    Show(ShowArgs),
    /// Search entries by name, service, username, email, URL, or notes
    Search(SearchArgs),
    /// Edit an entry
    Edit(EditArgs),
    /// Delete an entry
    Delete(DeleteArgs),
    /// Change the master password
    Passwd,
    /// Open the application window (a double-click does the same; also creates a missing vault)
    Gui(GuiArgs),
    /// Save an encrypted backup of the vault to a file
    Backup(BackupArgs),
    /// Replace the whole vault with a backup (the vault it replaces is kept)
    Restore(RestoreArgs),
    /// Copy this program to a USB drive (or folder); the vault is not copied
    Install(InstallArgs),
}

#[derive(Args)]
struct GenArgs {
    /// Password length
    #[arg(short, long, default_value_t = 20)]
    length: usize,
    /// Do not use uppercase letters
    #[arg(long)]
    no_upper: bool,
    /// Do not use lowercase letters
    #[arg(long)]
    no_lower: bool,
    /// Do not use digits
    #[arg(long)]
    no_digits: bool,
    /// Do not use symbols
    #[arg(long)]
    no_symbols: bool,
    /// Avoid characters that are easy to mix up (0 O 1 l I)
    #[arg(long)]
    no_ambiguous: bool,
    /// Also use hiragana (71 characters)
    #[arg(long)]
    hiragana: bool,
    /// Also use katakana (71 characters)
    #[arg(long)]
    katakana: bool,
    /// Also use the 2136 jōyō kanji
    #[arg(long)]
    kanji: bool,
    /// How many of the characters are kanji (default: the length shared evenly between the types)
    #[arg(long, value_name = "N", requires = "kanji")]
    kanji_count: Option<usize>,
    /// Display in groups of N characters separated by spaces, to be easy to type (spaces are not part of the password)
    #[arg(long, value_name = "N")]
    group: Option<usize>,
    /// Number of passwords to generate
    #[arg(short, long, default_value_t = 1)]
    count: usize,
}

#[derive(Args)]
struct PinArgs {
    /// Number of PIN digits
    #[arg(short, long, default_value_t = 6)]
    length: usize,
    /// Number of PINs to generate
    #[arg(short, long, default_value_t = 1)]
    count: usize,
}

#[derive(Args)]
struct InitArgs {
    /// Target time to unlock the vault (milliseconds); used to calibrate the Argon2id parameters
    #[arg(long, value_name = "MS", default_value_t = 1000)]
    target_ms: u64,
}

#[derive(Args)]
struct GuiArgs {
    /// Show a failure in a dialog: a double-click has no terminal to print it in
    #[arg(long, hide = true)]
    error_dialog: bool,
    #[command(flatten)]
    timeouts: Timeouts,
}

/// The two timers of the window.
#[derive(Args)]
struct Timeouts {
    /// Minutes without activity before the vault is locked
    #[arg(long, value_name = "MINUTES", default_value_t = 5, value_parser = clap::value_parser!(u64).range(1..=120))]
    idle_minutes: u64,
    /// Seconds before a copied password is cleared from the clipboard
    #[arg(long, value_name = "SECONDS", default_value_t = 20, value_parser = clap::value_parser!(u64).range(5..=300))]
    clear_seconds: u64,
}

#[derive(Args)]
struct BackupArgs {
    /// Destination file, for example backup.cmb (an existing file is not overwritten)
    file: PathBuf,
}

#[derive(Args)]
struct RestoreArgs {
    /// The backup file made by `cm backup` or the Backup page
    file: PathBuf,
    /// Skip the confirmation question
    #[arg(short, long)]
    yes: bool,
}

#[derive(Args)]
struct InstallArgs {
    /// Drive letter such as E: (or a folder) to install to; a drive that holds Windows is refused
    target: String,
    /// Skip the confirmation question
    #[arg(short, long)]
    yes: bool,
}

/// How to fill in an entry's password: typed at a hidden prompt, or generated randomly.
#[derive(Args)]
struct GenerateArgs {
    /// Generate a random password (letters, digits, symbols) instead of typing it
    #[arg(long)]
    generate: bool,
    /// Password length for --generate
    #[arg(long, default_value_t = 20, requires = "generate")]
    length: usize,
}

#[derive(Args)]
struct ListArgs {
    /// Show only the entries of this service (letter case is ignored)
    #[arg(long)]
    service: Option<String>,
}

#[derive(Args)]
#[command(group(clap::ArgGroup::new("other-secret").args(["pin", "secret_key"]).multiple(true)))]
struct AddArgs {
    /// Entry name (unique; letter case is ignored)
    name: String,
    /// Service the entry belongs to (for example GitHub); entries of one service are listed together
    #[arg(long, default_value = "")]
    service: String,
    /// Username
    #[arg(short, long, default_value = "")]
    username: String,
    /// Email address
    #[arg(long, default_value = "")]
    email: String,
    /// Website address
    #[arg(long, default_value = "")]
    url: String,
    /// Notes. Arguments are kept in the shell history, so do not put secrets here
    #[arg(long, default_value = "")]
    notes: String,
    /// Also store a secret key (typed at a hidden prompt), for example a 64-character backup key
    #[arg(long)]
    secret_key: bool,
    /// Also store a PIN (typed at a hidden prompt)
    #[arg(long)]
    pin: bool,
    /// Store no password, only the PIN and/or the secret key
    #[arg(long, requires = "other-secret", conflicts_with = "generate")]
    no_password: bool,
    #[command(flatten)]
    generate: GenerateArgs,
}

#[derive(Args)]
struct ShowArgs {
    /// Entry name
    name: String,
    /// Show the password temporarily, then clear the screen
    #[arg(long, conflicts_with_all = ["copy", "qr"])]
    reveal: bool,
    /// Copy the password to the clipboard, then clear it automatically
    #[arg(long, conflicts_with = "qr")]
    copy: bool,
    /// Show the password as a QR code (for a phone camera), then clear the screen
    #[arg(long)]
    qr: bool,
    /// With --reveal: display in groups of N characters separated by spaces (spaces are not part of the password; the secret key is grouped by 4 unless told otherwise)
    #[arg(long, value_name = "N", requires = "reveal")]
    group: Option<usize>,
    /// Let --reveal, --copy, or --qr act on the PIN instead of the password
    #[arg(long, conflicts_with = "secret_key")]
    pin: bool,
    /// Let --reveal, --copy, or --qr act on the secret key instead of the password
    #[arg(long)]
    secret_key: bool,
    /// Time (seconds) before the screen or clipboard is cleared
    #[arg(long, value_name = "SECONDS", value_parser = clap::value_parser!(u64).range(5..=300))]
    timeout: Option<u64>,
}

#[derive(Args)]
struct SearchArgs {
    /// The text to search for (letter case is ignored)
    query: String,
}

#[derive(Args)]
struct EditArgs {
    /// Name of the entry to edit
    name: String,
    /// Rename the entry
    #[arg(long, value_name = "NEW_NAME")]
    rename: Option<String>,
    /// Change the service (write --service= to remove it)
    #[arg(long)]
    service: Option<String>,
    /// Change the username (an empty value removes it)
    #[arg(short, long)]
    username: Option<String>,
    /// Change the email address (an empty value removes it)
    #[arg(long)]
    email: Option<String>,
    /// Change the website address
    #[arg(long)]
    url: Option<String>,
    /// Change the notes. Arguments are kept in the shell history, so do not put secrets here
    #[arg(long)]
    notes: Option<String>,
    /// Replace the password with one typed at a hidden prompt
    #[arg(long, conflicts_with = "generate")]
    password: bool,
    /// Remove the password (the entry must keep a PIN or a secret key)
    #[arg(long, conflicts_with_all = ["password", "generate"])]
    clear_password: bool,
    /// Replace the PIN with one typed at a hidden prompt
    #[arg(long)]
    pin: bool,
    /// Remove the PIN (the entry must keep a password or a secret key)
    #[arg(long, conflicts_with = "pin")]
    clear_pin: bool,
    /// Replace the secret key with one typed at a hidden prompt
    #[arg(long)]
    secret_key: bool,
    /// Remove the secret key (the entry must keep a password or a PIN)
    #[arg(long, conflicts_with = "secret_key")]
    clear_secret_key: bool,
    #[command(flatten)]
    generate: GenerateArgs,
}

#[derive(Args)]
struct DeleteArgs {
    /// Name of the entry to delete
    name: String,
    /// Skip the confirmation question
    #[arg(short, long)]
    yes: bool,
}

pub fn run() -> ExitCode {
    // `cm` alone (a double-click on cm.exe) opens the application; clap would print the help.
    let bare = std::env::args_os().len() == 1;
    // `gen` and `pin` do not use the vault, so a failure to determine its location is only
    // reported by the commands that need it.
    let result = if bare {
        location::default_location().and_then(|location| run_app(&location))
    } else {
        run_command(Cli::parse())
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Error: {message}");
            if bare {
                thread::sleep(ERROR_PAUSE);
            }
            ExitCode::FAILURE
        }
    }
}

fn run_command(cli: Cli) -> Result<(), String> {
    let location = cli
        .vault
        .map_or_else(location::default_location, |path| Ok(Location::named(path)));
    // The window asks about a vault at the old place itself; the commands cannot.
    if let Command::Gui(args) = &cli.command {
        return location.and_then(|location| run_gui(location, args));
    }
    let vault = location.as_ref().map_err(String::clone);
    let vault = || vault.and_then(command_vault);
    match cli.command {
        Command::Gen(args) => run_gen(&args),
        Command::Pin(args) => run_pin(&args),
        Command::Passphrase => {
            println!("{}", master_password::passphrase().as_str());
            Ok(())
        }
        Command::Init(args) => vault().and_then(|path| run_init(&path, &args)),
        Command::Check => vault().and_then(|path| run_check(&path)),
        Command::Add(args) => vault().and_then(|path| run_add(&path, args)),
        Command::List(args) => vault().and_then(|path| run_list(&path, &args)),
        Command::Show(args) => vault().and_then(|path| run_show(&path, &args)),
        Command::Search(args) => vault().and_then(|path| run_search(&path, &args)),
        Command::Edit(args) => vault().and_then(|path| run_edit(&path, args)),
        Command::Delete(args) => vault().and_then(|path| run_delete(&path, &args)),
        Command::Passwd => vault().and_then(|path| run_passwd(&path)),
        Command::Gui(_) => unreachable!("handled above"),
        Command::Backup(args) => vault().and_then(|path| run_backup(&path, &args)),
        Command::Restore(args) => vault().and_then(|path| run_restore(&path, &args)),
        // The vault is neither opened nor copied, so its location does not matter here.
        Command::Install(args) => run_install(&args),
    }
}

/// Starts the application: this program again as `cm gui`, without a console window, so the
/// window that is left is the application's own. The vault lock is checked first (and released
/// again at once), so a second double-click says why nothing opened instead of failing out of
/// sight in the hidden process.
fn run_app(location: &Location) -> Result<(), String> {
    // With only an old vault nothing is chosen yet, and locking would create the new folder.
    if location.only_old().is_none() {
        InstanceLock::acquire(&location.vault)?;
    }
    shell::spawn_hidden(&["gui".into(), "--error-dialog".into()])
}

/// The vault a command works on. An old vault is never used, or passed over, silently.
fn command_vault(location: &Location) -> Result<PathBuf, String> {
    if let Some(old) = location.only_old() {
        return Err(format!(
            "no vault at {new}, but one exists at the old location {old}.\n\
             Use it with --vault \"{old}\", or move its vault folder so the file is at {new}.\n\
             To start a new vault instead, pass --vault \"{new}\".",
            new = location.vault.display(),
            old = old.display()
        ));
    }
    if let Some(old) = &location.old {
        eprintln!(
            "Note: using {}; another vault at the old location {} is not used.",
            location.vault.display(),
            old.display()
        );
    }
    Ok(location.vault.clone())
}

fn check_count(count: usize) -> Result<(), String> {
    if (1..=100).contains(&count) {
        Ok(())
    } else {
        Err("--count must be between 1 and 100".to_string())
    }
}

// Passwords are printed to stdout (can be piped); notes are printed to stderr.
fn run_gen(args: &GenArgs) -> Result<(), String> {
    check_count(args.count)?;
    if args.group == Some(0) {
        return Err("--group must be 1 or more".to_string());
    }
    let cfg = Config {
        length: args.length,
        lower: !args.no_lower,
        upper: !args.no_upper,
        digits: !args.no_digits,
        symbols: !args.no_symbols,
        no_ambiguous: args.no_ambiguous,
        hiragana: args.hiragana,
        katakana: args.katakana,
        kanji: args.kanji,
        kanji_count: args.kanji_count,
    };

    for _ in 0..args.count {
        let password = generator::generate(&cfg)?;
        println!("{}", generator::group(&password, args.group.unwrap_or(0)));
    }

    let pool = generator::pool_size(&cfg)?;
    let bits = generator::password_bits(&cfg)?;
    eprintln!(
        "Strength: about {:.0} bits ({}) | {} characters from {} possibilities",
        bits,
        generator::strength_label(bits),
        args.length,
        pool
    );
    if generator::kanji_range(&cfg).is_some() {
        let count = cfg
            .kanji_count
            .unwrap_or_else(|| generator::default_kanji_count(&cfg));
        eprintln!("Kanji among them: {count}");
    }
    if args.group.is_some() {
        eprintln!("Spaces are only a display separator, not part of the password.");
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
        "Strength: about {:.0} bits ({}). A PIN is only safe if the application limits wrong attempts.",
        bits,
        generator::strength_label(bits)
    );
    Ok(())
}

fn read_password(prompt: &str) -> Result<Zeroizing<String>, String> {
    rpassword::prompt_password(prompt)
        .map(Zeroizing::new)
        .map_err(|e| format!("could not read the password: {e}"))
}

/// Asks for a new password twice (to catch typos at a hidden prompt).
fn read_new_password(label: &str, min_chars: usize) -> Result<Zeroizing<String>, String> {
    let password = read_password(&format!("{label}: "))?;
    if password.chars().count() < min_chars {
        return Err(format!("{label} must be at least {min_chars} characters"));
    }
    repeated(password)
}

/// A new master password; it must also pass the strength check.
fn read_new_master_password() -> Result<Zeroizing<String>, String> {
    let password = read_password("New master password: ")?;
    master_password::check(&password).map_err(|why| {
        format!("New master password {why} (`cm passphrase` suggests a strong one)")
    })?;
    repeated(password)
}

fn repeated(password: Zeroizing<String>) -> Result<Zeroizing<String>, String> {
    if *password != *read_password("Repeat password: ")? {
        return Err("the two passwords do not match".to_string());
    }
    Ok(password)
}

fn describe_params(params: &KdfParams) -> String {
    format!(
        "Argon2id: memory {} MiB, iterations {}, parallelism {}",
        params.memory_kib / 1024,
        params.iterations,
        params.parallelism
    )
}

/// "1 entry" / "N entries".
fn count_label(count: usize) -> String {
    if count == 1 {
        "1 entry".to_string()
    } else {
        format!("{count} entries")
    }
}

/// Checked before asking for a password, so we do not ask for a password for a vault that does
/// not exist.
fn ensure_vault_exists(vault_path: &Path) -> Result<(), String> {
    if vault_path.exists() {
        Ok(())
    } else {
        Err(vault::VaultError::NotFound(vault_path.to_path_buf()).into())
    }
}

fn run_init(vault_path: &Path, args: &InitArgs) -> Result<(), String> {
    if !(200..=10_000).contains(&args.target_ms) {
        return Err("--target-ms must be between 200 and 10000".to_string());
    }
    // Check first so we do not ask for a password for a vault that will not be created.
    // `vault::create` checks again as the last safeguard.
    if vault_path.exists() {
        return Err(vault::VaultError::AlreadyExists(vault_path.to_path_buf()).into());
    }

    let password = read_new_master_password()?;

    // The Argon2id parameters are measured by the running program, so a vault used for real must
    // be created by the cm.exe from the release build.
    if cfg!(debug_assertions) {
        eprintln!("Warning: this is a debug build. For a real vault, run init with dist\\USB\\bin\\cm.exe.");
    }
    eprintln!("Measuring this computer's speed (a few seconds)...");
    let params = vault::calibrate(Duration::from_millis(args.target_ms))?;
    let started = Instant::now();
    vault::create(vault_path, &password, params)?;

    println!("Vault created: {}", vault_path.display());
    println!("  {}", describe_params(&params));
    println!(
        "  Time to derive the key: {:.2} seconds",
        started.elapsed().as_secs_f64()
    );
    println!("If the master password is forgotten, the vault contents cannot be recovered.");
    Ok(())
}

/// Checks that the vault exists and is not in a delay, and only then asks for the master
/// password. All before the prompt, so we do not ask for a password that is certain to be
/// refused.
fn ask_master(vault_path: &Path, prompt: &str) -> Result<Zeroizing<String>, String> {
    ensure_vault_exists(vault_path)?;
    vault::check_delay(vault_path)?;
    read_password(prompt)
}

fn run_check(vault_path: &Path) -> Result<(), String> {
    let password = ask_master(vault_path, MASTER_PROMPT)?;
    let started = Instant::now();
    let opened = vault::open_throttled(vault_path, &password)?;

    println!("Vault valid: {}", vault_path.display());
    println!("  Format: version {}", opened.file_version());
    println!("  Created: {}", clock::format_utc(opened.data.created_at));
    println!("  {}", describe_params(&opened.params));
    println!(
        "  Unlock time: {:.2} seconds",
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

/// Asks for the master password and opens the vault. The password is returned for the commands
/// that compare it with another password.
fn open_vault(vault_path: &Path, prompt: &str) -> Result<(Vault, Zeroizing<String>), String> {
    let password = ask_master(vault_path, prompt)?;
    let vault = vault::open_throttled(vault_path, &password)?;
    Ok((vault, password))
}

/// Tells the user that the save has just upgraded a version 1 vault.
fn report_upgrade(legacy_copy: Option<PathBuf>) {
    if let Some(copy) = legacy_copy {
        eprintln!("{}", vault::upgrade_notice(&copy));
    }
}

/// Opens the vault, runs `change` on its contents, then saves and prints its message.
/// If `change` fails, the vault file is not touched. The instance lock is taken before the
/// password prompt and kept until the save is done, so an open window and this command cannot
/// overwrite each other's changes.
fn modify_vault(
    vault_path: &Path,
    change: impl FnOnce(&mut VaultData) -> Result<String, String>,
) -> Result<(), String> {
    ensure_vault_exists(vault_path)?;
    let _lock = InstanceLock::acquire(vault_path)?;
    let (mut vault, _) = open_vault(vault_path, MASTER_PROMPT)?;
    let message = change(&mut vault.data)?;
    report_upgrade(vault::save(vault_path, &vault)?);
    println!("{message}");
    Ok(())
}

/// A secret key typed twice at a hidden prompt, cleaned as it will be stored.
fn read_secret_key() -> Result<Zeroizing<String>, String> {
    let key = vault::clean_secret_key(&read_password("Secret key: ")?);
    if key.is_empty() {
        return Err("the secret key is empty".to_string());
    }
    if *key != *vault::clean_secret_key(&read_password("Repeat secret key: ")?) {
        return Err("the two secret keys do not match".to_string());
    }
    Ok(key)
}

/// A PIN typed twice at a hidden prompt.
fn read_pin() -> Result<Zeroizing<String>, String> {
    read_new_password("PIN", 1)
}

/// An entry's password: random if requested, otherwise typed at a hidden prompt.
fn choose_password(args: &GenerateArgs) -> Result<Zeroizing<String>, String> {
    if args.generate {
        generator::generate(&Config {
            length: args.length,
            ..Config::default()
        })
    } else {
        read_new_password("Entry password", 1)
    }
}

fn run_add(vault_path: &Path, args: AddArgs) -> Result<(), String> {
    let name = args.name.trim().to_string();
    modify_vault(vault_path, |data| {
        // Checked before the prompt so we do not ask for a password for a name that is certain
        // to be refused; `add` checks again.
        data.check_name(&name, None)?;
        let password = if args.no_password {
            Zeroizing::new(String::new())
        } else {
            choose_password(&args.generate)?
        };
        let mut entry = Entry::new(
            name.clone(),
            &args.service,
            args.username,
            password,
            args.url,
            args.notes,
            clock::now_unix(),
        );
        entry.email = args.email.trim().to_string();
        if args.pin {
            entry.set_pin(read_pin()?);
        }
        if args.secret_key {
            entry.set_secret_key(&read_secret_key()?);
        }
        data.add(entry)?;
        let mut message = format!("Entry added: {name}");
        if args.generate.generate {
            message.push_str(&format!(
                "\nA random {}-character password was saved; view it with: cm show \"{name}\" --reveal",
                args.generate.length
            ));
        }
        Ok(message)
    })
}

fn run_edit(vault_path: &Path, args: EditArgs) -> Result<(), String> {
    let changes_password = args.password || args.generate.generate;
    let changes_requested = changes_password
        || args.clear_password
        || args.pin
        || args.clear_pin
        || args.secret_key
        || args.clear_secret_key
        || args.rename.is_some()
        || args.service.is_some()
        || args.username.is_some()
        || args.email.is_some()
        || args.url.is_some()
        || args.notes.is_some();
    if !changes_requested {
        return Err("nothing to change; see the options with: cm edit --help".to_string());
    }
    modify_vault(vault_path, |data| {
        // Checked before the password prompt; `update` checks again.
        let index = data.position(&args.name)?;
        if let Some(new_name) = &args.rename {
            data.check_name(new_name.trim(), Some(index))?;
        }
        let password = if changes_password {
            Some(choose_password(&args.generate)?)
        } else {
            args.clear_password.then(Zeroizing::default)
        };
        let pin = if args.pin {
            Some(read_pin()?)
        } else {
            args.clear_pin.then(Zeroizing::default)
        };
        let secret_key = if args.secret_key {
            Some(read_secret_key()?)
        } else {
            args.clear_secret_key.then(Zeroizing::default)
        };
        let changes = Changes {
            rename: args.rename,
            service: args.service,
            username: args.username,
            email: args.email,
            url: args.url,
            notes: args.notes,
            password,
            pin,
            secret_key,
            icon: None,
        };
        let entry = data.update(&args.name, changes, clock::now_unix())?;
        Ok(format!("Entry updated: {}", entry.name))
    })
}

/// A yes/no question in the terminal; only the answer "yes" counts as agreement.
fn confirm(question: &str) -> Result<bool, String> {
    eprint!("{question} Type 'yes' then Enter: ");
    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .map_err(|e| format!("could not read the answer: {e}"))?;
    Ok(answer.trim().eq_ignore_ascii_case("yes"))
}

fn run_delete(vault_path: &Path, args: &DeleteArgs) -> Result<(), String> {
    modify_vault(vault_path, |data| {
        let name = data.entries[data.position(&args.name)?].name.clone();
        if !args.yes && !confirm(&format!("Permanently delete the entry '{name}'?"))? {
            return Err("cancelled; nothing was deleted".to_string());
        }
        data.remove(&name)?;
        Ok(format!("Entry deleted: {name}"))
    })
}

fn print_field(label: &str, value: &str) {
    let value = if value.is_empty() { "-" } else { value };
    println!("{label:<10}: {value}");
}

fn run_show(vault_path: &Path, args: &ShowArgs) -> Result<(), String> {
    if args.timeout.is_some() && !(args.reveal || args.copy || args.qr) {
        return Err("--timeout only works with --reveal, --copy, or --qr".to_string());
    }
    if args.group == Some(0) {
        return Err("--group must be 1 or more".to_string());
    }
    if (args.pin || args.secret_key) && !(args.reveal || args.copy || args.qr) {
        return Err("--pin and --secret-key only work with --reveal, --copy, or --qr".to_string());
    }
    let (vault, _) = open_vault(vault_path, MASTER_PROMPT)?;
    let entry = &vault.data.entries[vault.data.position(&args.name)?];
    let (chosen, what, noun, default_group) = if args.secret_key {
        (&entry.secret_key, "Secret key", "secret key", KEY_GROUP)
    } else if args.pin {
        (&entry.pin, "PIN", "PIN", 0)
    } else {
        (&entry.password, "Password", "password", 0)
    };
    if chosen.is_empty() && (args.reveal || args.copy || args.qr) {
        return Err(format!(
            "this entry has no {noun} (--pin and --secret-key choose another secret)"
        ));
    }
    // An empty value prints as "-"; otherwise only the secret that was asked for is shown.
    let line = |value: &str, selected: bool| {
        Zeroizing::new(if value.is_empty() {
            String::new()
        } else if args.reveal && selected {
            generator::group(value, args.group.unwrap_or(default_group))
        } else {
            "******** (show with --reveal, --copy, or --qr)".to_string()
        })
    };
    print_field("Name", &entry.name);
    print_field("Service", &entry.service);
    print_field("Username", &entry.username);
    print_field("Email", &entry.email);
    print_field(
        "Password",
        &line(&entry.password, !(args.pin || args.secret_key)),
    );
    print_field("PIN", &line(&entry.pin, args.pin));
    print_field("Secret key", &line(&entry.secret_key, args.secret_key));
    print_field("URL", &entry.url);
    print_field("Notes", &entry.notes);
    print_field("Created", &clock::format_utc(entry.created_at));
    print_field("Updated", &clock::format_utc(entry.updated_at));

    // The rest of the command waits a few seconds; there is no need to hold the whole vault in
    // memory.
    let secret = Zeroizing::new(chosen.clone());
    drop(vault);
    let seconds = |default| args.timeout.unwrap_or(default);
    if args.reveal {
        clear_screen_after(seconds(REVEAL_SECONDS));
    }
    if args.copy {
        copy_for_a_while(what, &secret, seconds(COPY_SECONDS))?;
    }
    if args.qr {
        println!("{}", qr::terminal(&secret)?.as_str());
        eprintln!(
            "Scan with a phone camera (image drawn for a dark terminal; the result is the {} only).",
            noun
        );
        clear_screen_after(seconds(QR_SECONDS));
    }
    Ok(())
}

/// If the output is a terminal: waits `seconds` and then clears the screen, so the password or
/// QR does not stay behind. If the output is redirected (pipe/file) there is nothing to wait for.
fn clear_screen_after(seconds: u64) {
    if !io::stdout().is_terminal() {
        return;
    }
    eprintln!("The screen will be cleared in {seconds} seconds (Ctrl+C cancels the clearing).");
    thread::sleep(Duration::from_secs(seconds));
    // Full name because `Command` in this file is the list of cm commands.
    let mut clear = if cfg!(windows) {
        let mut cls = std::process::Command::new("cmd");
        cls.args(["/C", "cls"]);
        cls
    } else {
        std::process::Command::new("clear")
    };
    if !clear.status().is_ok_and(|status| status.success()) {
        eprintln!(
            "Warning: the screen could not be cleared automatically; clear it yourself (cls)."
        );
    }
}

/// Copies to the clipboard and then waits here, because the clipboard can only be cleared while
/// the program is still running. The content is left alone if the user has replaced it.
fn copy_for_a_while(what: &str, secret: &str, seconds: u64) -> Result<(), String> {
    let mut clipboard = Clipboard::system(Duration::from_secs(seconds));
    clipboard.copy(secret, Instant::now())?;
    eprintln!(
        "{what} copied. Do not close this window: the clipboard is cleared in {seconds} seconds (Ctrl+C cancels the clearing)."
    );
    thread::sleep(Duration::from_secs(seconds));
    if clipboard.clear_now()? {
        println!("Clipboard cleared.");
    } else {
        println!("The clipboard now holds something else; left untouched.");
    }
    Ok(())
}

/// The display width of the widest value of a column, at least `min` (the header's width).
fn column_width(entries: &[&Entry], value: fn(&Entry) -> &str, min: usize) -> usize {
    let widest = entries.iter().map(|e| value(e).chars().count()).max();
    widest.unwrap_or(0).max(min)
}

/// A compact table (without passwords); order follows `VaultData::search`. The SERVICE column
/// only appears when at least one of the entries has a service.
fn print_entries(entries: Vec<&Entry>, none_message: &str) {
    if entries.is_empty() {
        println!("{none_message}");
        return;
    }
    let name_w = column_width(&entries, |e| &e.name, 4);
    let user_w = column_width(&entries, |e| &e.username, 8);
    let service_w = column_width(&entries, |e| &e.service, 7);
    let show_service = entries.iter().any(|e| !e.service.is_empty());
    // A row without a URL does not need trailing spaces.
    let print_row = |name: &str, service: &str, username: &str, url: &str| {
        let service_cell = if show_service {
            format!("{service:<service_w$}  ")
        } else {
            String::new()
        };
        let row = format!("{name:<name_w$}  {service_cell}{username:<user_w$}  {url}");
        println!("{}", row.trim_end());
    };
    print_row("NAME", "SERVICE", "USERNAME", "URL");
    for e in &entries {
        print_row(&e.name, &e.service, &e.username, &e.url);
    }
    println!("{}", count_label(entries.len()));
}

fn run_list(vault_path: &Path, args: &ListArgs) -> Result<(), String> {
    let (vault, _) = open_vault(vault_path, MASTER_PROMPT)?;
    match &args.service {
        Some(service) => print_entries(
            vault.data.in_service(service),
            "No entries for this service.",
        ),
        None => print_entries(
            vault.data.search(""),
            "The vault is empty. Add an entry with: cm add NAME",
        ),
    }
    Ok(())
}

fn run_search(vault_path: &Path, args: &SearchArgs) -> Result<(), String> {
    let (vault, _) = open_vault(vault_path, MASTER_PROMPT)?;
    print_entries(vault.data.search(&args.query), "No matching entries.");
    Ok(())
}

fn run_passwd(vault_path: &Path) -> Result<(), String> {
    ensure_vault_exists(vault_path)?;
    let _lock = InstanceLock::acquire(vault_path)?;
    let (mut vault, old_password) = open_vault(vault_path, "Old master password: ")?;
    let new_password = read_new_master_password()?;
    if *new_password == *old_password {
        return Err("the new master password is the same as the old one".to_string());
    }
    eprintln!("Measuring this computer's speed (a few seconds)...");
    let measured = vault::calibrate(vault::UNLOCK_TARGET)?;
    report_upgrade(vault::change_password(
        vault_path,
        &new_password,
        measured,
        &mut vault,
    )?);
    println!("  {}", describe_params(&vault.params));
    println!("Master password changed. The .bak file was updated too, so it can no longer be opened with the old password.");
    println!("Old copies of the vault that you saved elsewhere still use the old password.");
    offer_to_delete_old_copies(vault_path)
}

/// Lists the old copies beside the vault and deletes them if the user says so.
fn offer_to_delete_old_copies(vault_path: &Path) -> Result<(), String> {
    let copies = vault::old_copies(vault_path)?;
    if copies.is_empty() {
        return Ok(());
    }
    println!("These copies beside the vault still open with an old master password:");
    for copy in &copies {
        println!("  {}", copy.display());
    }
    println!("Deleting cannot be undone; a copy may hold entries you have removed since.");
    if confirm("Delete these copies?")? {
        let deleted = vault::delete_old_copies(vault_path)?;
        println!("Deleted: {deleted}.");
    } else {
        println!("The copies were kept.");
    }
    Ok(())
}

fn run_gui(location: Location, args: &GuiArgs) -> Result<(), String> {
    let options = gui::Options {
        idle: args.timeouts.idle(),
        clear_after: args.timeouts.clear_after(),
    };
    let result = gui::run(location, &options);
    if let (Err(message), true) = (&result, args.error_dialog) {
        gui::show_error(message);
    }
    result
}

impl Timeouts {
    fn idle(&self) -> Duration {
        Duration::from_secs(self.idle_minutes * 60)
    }

    fn clear_after(&self) -> Duration {
        Duration::from_secs(self.clear_seconds)
    }
}

fn run_backup(vault_path: &Path, args: &BackupArgs) -> Result<(), String> {
    ensure_vault_exists(vault_path)?;
    // Checked before the prompt; `vault::backup_to_file` checks again as the last safeguard.
    if args.file.exists() {
        return Err(vault::VaultError::AlreadyExists(args.file.clone()).into());
    }
    let (vault, _) = open_vault(vault_path, MASTER_PROMPT)?;
    vault::backup_to_file(&args.file, &vault)?;

    println!(
        "Backup created and checked: {} ({})",
        args.file.display(),
        count_label(vault.data.entries.len())
    );
    println!(
        "It can only be opened with the master password you just typed (even after `cm passwd`)."
    );
    println!("This file contains ALL passwords. Keep it apart from the vault.");
    Ok(())
}

fn run_restore(vault_path: &Path, args: &RestoreArgs) -> Result<(), String> {
    let bytes = std::fs::read(&args.file)
        .map_err(|e| format!("backup file {} cannot be read: {e}", args.file.display()))?;
    // Checked before the prompt, so no password is asked for a file that cannot be a backup.
    if !bytes.starts_with(vault::BACKUP_MAGIC) {
        return Err(vault::VaultError::NotABackup.into());
    }
    let _lock = InstanceLock::acquire(vault_path)?;
    let password = read_password("Master password of the backup: ")?;
    let backup = vault::open_backup(&bytes, &password).map_err(|e| match e {
        vault::VaultError::WrongPasswordOrCorrupt => {
            "wrong password for this backup, or the backup file is corrupt/modified".to_string()
        }
        other => other.to_string(),
    })?;
    let entries = count_label(backup.data.entries.len());
    eprintln!("Backup valid: {entries}.");
    if vault_path.exists() {
        eprintln!(
            "This replaces the whole vault at {}. The master password becomes the backup's.",
            vault_path.display()
        );
    }
    if !args.yes && !confirm("Restore this backup?")? {
        return Err("cancelled; the vault was not changed".to_string());
    }
    let kept = vault::restore(vault_path, &backup)?;

    println!("Vault restored from the backup: {entries}.");
    if let Some(kept) = kept {
        println!("The vault it replaced is kept as {}.", kept.display());
    }
    Ok(())
}

fn run_install(args: &InstallArgs) -> Result<(), String> {
    let target = install::normalize_target(&args.target);
    let question = format!(
        "Copy cm.exe and README.txt to {}? Files with those names there are replaced; the vault is not touched.",
        target.display()
    );
    if !args.yes && !confirm(&question)? {
        return Err("cancelled; nothing was copied".to_string());
    }
    let done = install::install_running(&target).map_err(|e| e.to_string())?;
    print_installed(&done);
    Ok(())
}

fn print_installed(done: &Installed) {
    let program = install::display_path(&done.program);
    let replaced = if done.replaced {
        "; an older copy was replaced"
    } else {
        ""
    };
    println!(
        "Installed and checked: {program} ({} KB, read back and identical to this program{replaced}).",
        done.kilobytes
    );
    println!("README.txt was written beside it.");
    let vault = install::display_path(&done.vault);
    if done.vault_found {
        println!("That copy uses the vault at {vault}, which was found and left untouched.");
    } else {
        println!(
            "That copy uses the vault at {vault}, which does not exist yet: open the program there to create one or restore a backup."
        );
    }
    if done.old_copy {
        println!("A program in the bin folder of that drive was left alone; delete it when you no longer need it.");
    }
}

#[cfg(test)]
mod tests;
