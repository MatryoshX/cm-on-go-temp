// The JSON API for the web UI: one `Session` holds the open vault and serves every endpoint.
// This module knows nothing about HTTP (that is mod.rs's job); its input is only the endpoint
// name and the JSON body, so it can be tested directly.
//
// The vault logic (add/edit/delete/search) uses the same `VaultData` functions as the CLI. The
// theme setting (`/api/settings`, `/api/theme`) needs no open vault: the unlock page uses it too.
//
// About secrets:
// - The master password is only used to open or create the vault (and to check it again before
//   changing it); it is not kept. The open vault holds the random data key, so saving needs
//   neither the password nor a new Argon2id run (vault format version 2).
// - Entry lists and details never contain the password, the PIN, or the secret key; they only
//   say whether there is one. Each leaves through its own endpoint (`/api/password`, `/api/pin`,
//   `/api/secret-key`) or through `/api/copy`, on explicit request.
// - Error messages never contain the request content (serde messages can include the value).

use crate::base64;
use crate::clipboard::Clipboard;
use crate::clock;
use crate::generator::{self, Config};
use crate::install::{self, InstallError};
use crate::master_password;
use crate::qr;
use crate::settings::{self, Theme};
use crate::vault::{self, Changes, Entry, Vault, VaultData, VaultError};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// The answer to one API call. `quit` means the server must stop after answering.
pub struct Reply {
    pub status: u16,
    pub body: Value,
    pub quit: bool,
}

struct ApiError {
    status: u16,
    message: String,
}

impl ApiError {
    fn new(status: u16, message: &str) -> Self {
        Self {
            status,
            message: message.to_string(),
        }
    }

    fn locked() -> Self {
        Self::new(401, "vault is locked")
    }
}

impl From<VaultError> for ApiError {
    fn from(e: VaultError) -> Self {
        let status = match e {
            VaultError::WrongPasswordOrCorrupt => 401,
            VaultError::EntryNotFound(_) => 404,
            VaultError::EntryExists(_) | VaultError::AlreadyExists(_) => 409,
            VaultError::InvalidEntry(_) | VaultError::NotABackup => 400,
            VaultError::TooManyAttempts(_) => 429,
            _ => 500,
        };
        Self {
            status,
            message: e.to_string(),
        }
    }
}

/// A request that cannot be carried out is a mistake in the request; a failing drive is not.
impl From<InstallError> for ApiError {
    fn from(e: InstallError) -> Self {
        let status = match e {
            InstallError::Rejected(_) => 400,
            InstallError::Failed(_) => 500,
        };
        Self {
            status,
            message: e.to_string(),
        }
    }
}

/// An error from the generator (nonsensical settings) is a mistake in the request.
impl From<String> for ApiError {
    fn from(message: String) -> Self {
        Self {
            status: 400,
            message,
        }
    }
}

pub struct Session {
    path: PathBuf,
    unlocked: Option<Vault>,
    clipboard: Clipboard,
    idle: Duration,
    /// How long opening a newly created vault should take (tests make it tiny).
    unlock_target: Duration,
}

/// The master password, for unlocking an existing vault or creating a new one.
#[derive(Deserialize)]
struct PasswordRequest {
    password: String,
}

#[derive(Deserialize)]
struct QueryRequest {
    #[serde(default)]
    query: String,
}

#[derive(Deserialize)]
struct NameRequest {
    name: String,
}

/// Which secret of an entry is meant.
#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum Field {
    #[default]
    Password,
    Pin,
    SecretKey,
}

/// Exactly one of `name` (a secret of that entry, the password unless `field` says otherwise) or
/// `text` (for example a generator result).
#[derive(Deserialize)]
struct CopyRequest {
    name: Option<String>,
    text: Option<String>,
    #[serde(default)]
    field: Field,
}

#[derive(Deserialize)]
struct AddRequest {
    name: String,
    #[serde(default)]
    service: String,
    #[serde(default)]
    username: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    notes: String,
    /// An entry needs at least one of password, PIN, and secret key (checked by `VaultData::add`).
    #[serde(default)]
    password: String,
    #[serde(default)]
    pin: String,
    #[serde(default)]
    secret_key: String,
    #[serde(default)]
    icon: String,
}

/// Fields that are not sent stay unchanged; an empty password, PIN, or secret key means it is
/// not replaced, and the matching `clear_*` flag removes it.
#[derive(Deserialize)]
struct EditRequest {
    name: String,
    rename: Option<String>,
    service: Option<String>,
    username: Option<String>,
    email: Option<String>,
    url: Option<String>,
    notes: Option<String>,
    password: Option<String>,
    #[serde(default)]
    clear_password: bool,
    pin: Option<String>,
    #[serde(default)]
    clear_pin: bool,
    secret_key: Option<String>,
    #[serde(default)]
    clear_secret_key: bool,
    icon: Option<String>,
}

#[derive(Deserialize)]
struct ThemeRequest {
    theme: Theme,
}

#[derive(Deserialize)]
struct PasswdRequest {
    current: String,
    new: String,
}

/// A backup file (base64) and the master password it was made with.
#[derive(Deserialize)]
struct RestoreRequest {
    file: String,
    password: String,
}

/// The drive letter (for example `E:`) or folder to install the program to.
#[derive(Deserialize)]
struct InstallRequest {
    target: String,
}

#[derive(Deserialize)]
struct GenerateRequest {
    #[serde(default)]
    pin: bool,
    length: usize,
    lower: bool,
    upper: bool,
    digits: bool,
    symbols: bool,
    #[serde(default)]
    hiragana: bool,
    #[serde(default)]
    katakana: bool,
    #[serde(default)]
    kanji: bool,
}

fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, ApiError> {
    serde_json::from_slice(body).map_err(|_| ApiError::new(400, "invalid request"))
}

impl Session {
    /// `idle` is only passed on to the page (so it also clears the screen); what stops the
    /// server is the loop in mod.rs.
    pub fn new(path: PathBuf, clipboard: Clipboard, idle: Duration) -> Self {
        Self {
            path,
            unlocked: None,
            clipboard,
            idle,
            unlock_target: vault::UNLOCK_TARGET,
        }
    }

    /// When the clipboard must be cleared next.
    pub fn clipboard_due(&self) -> Option<Instant> {
        self.clipboard.due()
    }

    /// Clears the clipboard if its time has come.
    pub fn tick(&mut self, now: Instant) {
        report_clear(self.clipboard.clear_if_due(now));
    }

    /// Locks: the vault and its data key are dropped (overwritten with zeros), and the
    /// clipboard is cleared.
    pub fn lock(&mut self) {
        self.unlocked = None;
        report_clear(self.clipboard.clear_now());
    }

    pub fn handle(&mut self, endpoint: &str, body: &[u8]) -> Reply {
        match self.dispatch(endpoint, body) {
            Ok(body) => Reply {
                status: 200,
                body,
                quit: endpoint == "/api/quit",
            },
            Err(e) => Reply {
                status: e.status,
                body: json!({ "error": e.message }),
                quit: false,
            },
        }
    }

    fn dispatch(&mut self, endpoint: &str, body: &[u8]) -> Result<Value, ApiError> {
        match endpoint {
            "/api/status" => Ok(json!({ "exists": self.path.exists() })),
            "/api/settings" => Ok(json!({ "theme": settings::load_theme(&self.path) })),
            "/api/theme" => {
                let request: ThemeRequest = parse(body)?;
                settings::save_theme(&self.path, request.theme)
                    .map_err(|e| ApiError::new(500, &e))?;
                Ok(json!({ "theme": request.theme }))
            }
            "/api/create" => self.create_vault(parse(body)?),
            "/api/unlock" => self.unlock(parse(body)?),
            "/api/generate" => generate(&parse(body)?),
            "/api/passphrase" => {
                Ok(json!({ "passphrase": master_password::passphrase().as_str() }))
            }
            "/api/quit" => {
                self.lock();
                Ok(json!({}))
            }
            "/api/copy" => self.copy(parse(body)?),
            "/api/qr" => {
                let request: NameRequest = parse(body)?;
                let data = &self.open()?.data;
                let (width, dark) =
                    qr::modules(&data.entries[data.position(&request.name)?].password)?;
                Ok(json!({ "width": width, "dark": dark }))
            }
            "/api/entries" => {
                let request: QueryRequest = parse(body)?;
                Ok(list_entries(&self.open()?.data, &request.query))
            }
            "/api/entry" => {
                let request: NameRequest = parse(body)?;
                Ok(entry_details(&self.open()?.data, &request.name)?)
            }
            "/api/password" => {
                let request: NameRequest = parse(body)?;
                let data = &self.open()?.data;
                Ok(json!({ "password": data.entries[data.position(&request.name)?].password }))
            }
            "/api/pin" => {
                let request: NameRequest = parse(body)?;
                let data = &self.open()?.data;
                Ok(json!({ "pin": data.entries[data.position(&request.name)?].pin }))
            }
            "/api/secret-key" => {
                let request: NameRequest = parse(body)?;
                let data = &self.open()?.data;
                Ok(json!({ "secret_key": data.entries[data.position(&request.name)?].secret_key }))
            }
            "/api/passwd" => self.change_password(parse(body)?),
            "/api/delete-old-copies" => self.delete_old_copies(),
            "/api/backup" => self.backup(),
            "/api/restore" => self.restore(parse(body)?),
            "/api/install" => self.install(parse(body)?),
            "/api/add" => {
                let request: AddRequest = parse(body)?;
                self.modify(|data| add_entry(data, request))
            }
            "/api/edit" => {
                let request: EditRequest = parse(body)?;
                self.modify(|data| edit_entry(data, request))
            }
            "/api/delete" => {
                let request: NameRequest = parse(body)?;
                self.modify(|data| {
                    data.remove(&request.name)?;
                    Ok(json!({}))
                })
            }
            _ => Err(ApiError::new(404, "unknown endpoint")),
        }
    }

    fn open(&self) -> Result<&Vault, ApiError> {
        self.unlocked.as_ref().ok_or_else(ApiError::locked)
    }

    fn unlock(&mut self, request: PasswordRequest) -> Result<Value, ApiError> {
        self.open_with(&Zeroizing::new(request.password))
    }

    /// Opens the vault file with `password` and keeps it open for this session.
    fn open_with(&mut self, password: &str) -> Result<Value, ApiError> {
        let vault = vault::open_throttled(&self.path, password)?;
        let count = vault.data.entries.len();
        self.unlocked = Some(vault);
        Ok(json!({ "count": count, "idle_seconds": self.idle.as_secs() }))
    }

    /// Creates the vault when there is none yet (the page asks for the password twice), with
    /// Argon2id parameters measured on this computer, and opens it. Like `cm init`, this should
    /// run in the release build: the measurement reflects the speed of the running program.
    fn create_vault(&mut self, request: PasswordRequest) -> Result<Value, ApiError> {
        let password = Zeroizing::new(request.password);
        master_password::check(&password)
            .map_err(|why| ApiError::new(400, &format!("master password {why}")))?;
        if self.path.exists() {
            return Err(ApiError::new(409, "a vault already exists"));
        }
        let params = vault::calibrate(self.unlock_target)?;
        vault::create(&self.path, &password, params)?;
        self.open_with(&password)
    }

    /// Copies to this computer's clipboard through the server (not through the browser), so it
    /// can be excluded from the history/cloud clipboard and cleared automatically.
    fn copy(&mut self, request: CopyRequest) -> Result<Value, ApiError> {
        let vault = self.unlocked.as_ref().ok_or_else(ApiError::locked)?;
        let secret = match (request.name, request.text) {
            (Some(name), None) => {
                let data = &vault.data;
                let entry = &data.entries[data.position(&name)?];
                let secret = match request.field {
                    Field::Password => &entry.password,
                    Field::Pin => &entry.pin,
                    Field::SecretKey => &entry.secret_key,
                };
                if secret.is_empty() {
                    return Err(ApiError::new(
                        400,
                        "this entry has nothing of that kind to copy",
                    ));
                }
                Zeroizing::new(secret.clone())
            }
            (None, Some(text)) => Zeroizing::new(text),
            _ => return Err(ApiError::new(400, "invalid request")),
        };
        self.clipboard
            .copy(&secret, Instant::now())
            .map_err(|e| ApiError::new(500, &e))?;
        Ok(json!({ "clear_seconds": self.clipboard.clear_after().as_secs() }))
    }

    /// Changes the master password. The current password is asked for again (like `cm passwd`)
    /// and checked against the vault file, with the same delay after wrong attempts as
    /// unlocking, so that someone who happens to use the open browser cannot change it. If
    /// writing fails halfway, the keys held in memory may differ from the file, so the session
    /// is locked again.
    fn change_password(&mut self, request: PasswdRequest) -> Result<Value, ApiError> {
        let vault = self.unlocked.as_mut().ok_or_else(ApiError::locked)?;
        let (current, new) = (Zeroizing::new(request.current), Zeroizing::new(request.new));
        master_password::check(&new)
            .map_err(|why| ApiError::new(400, &format!("new master password {why}")))?;
        if *new == *current {
            return Err(ApiError::new(
                400,
                "new master password is the same as the old one",
            ));
        }
        vault::open_throttled(&self.path, &current)?;
        let measured = vault::calibrate(self.unlock_target)?;
        match vault::change_password(&self.path, &new, measured, vault) {
            Ok(legacy_copy) => report_upgrade(legacy_copy),
            Err(e) => {
                self.lock();
                return Err(ApiError {
                    status: 500,
                    message: format!("{e}; vault locked again, reopen it to check its contents"),
                });
            }
        }
        Ok(json!({ "old_copies": old_copy_names(&self.path) }))
    }

    /// Deletes the old copies beside the vault. The page sends no file names, so nothing else
    /// can be deleted this way.
    fn delete_old_copies(&self) -> Result<Value, ApiError> {
        self.open()?;
        Ok(json!({ "deleted": vault::delete_old_copies(&self.path)? }))
    }

    /// The backup file for the open vault, as base64 for the page to save through the browser.
    fn backup(&self) -> Result<Value, ApiError> {
        let vault = self.open()?;
        Ok(json!({
            "file": base64::encode(&vault::backup(vault)?),
            "entries": vault.data.entries.len(),
        }))
    }

    /// Replaces the vault with a backup and keeps it open. An existing vault can only be
    /// replaced from an unlocked session; without a vault (a new flash drive) the page offers
    /// this on the start screen. The backup's own master password is asked for, and becomes the
    /// vault's. Nothing is changed unless the backup opens.
    fn restore(&mut self, request: RestoreRequest) -> Result<Value, ApiError> {
        if self.unlocked.is_none() && self.path.exists() {
            return Err(ApiError::locked());
        }
        let password = Zeroizing::new(request.password);
        let bytes =
            base64::decode(&request.file).ok_or_else(|| ApiError::new(400, "invalid request"))?;
        let backup = vault::open_backup(&bytes, &password).map_err(|e| match e {
            VaultError::WrongPasswordOrCorrupt => ApiError::new(
                400,
                "wrong password for this backup, or the backup file is corrupt/modified",
            ),
            other => other.into(),
        })?;
        let kept = vault::restore(&self.path, &backup)?;
        let count = backup.data.entries.len();
        self.unlocked = Some(backup);
        Ok(json!({
            "count": count,
            "idle_seconds": self.idle.as_secs(),
            "kept": kept.map(|path| path.display().to_string()),
        }))
    }

    /// Copies the running program to a drive. It writes files outside the vault folder, so like
    /// the other actions it needs an open session; the vault itself is not touched.
    fn install(&self, request: InstallRequest) -> Result<Value, ApiError> {
        self.open()?;
        let done = install::install_running(&install::normalize_target(&request.target))?;
        Ok(json!({
            "program": install::display_path(&done.program),
            "replaced": done.replaced,
            "kilobytes": done.kilobytes,
            "vault": install::display_path(&done.vault),
            "vault_found": done.vault_found,
            "old_copy": done.old_copy,
        }))
    }

    /// Applies `change` to the open vault and then saves it to disk. If saving fails, the
    /// in-memory contents may differ from the disk, so the session is locked again and the user
    /// reopens from the file.
    fn modify(
        &mut self,
        change: impl FnOnce(&mut VaultData) -> Result<Value, VaultError>,
    ) -> Result<Value, ApiError> {
        let vault = self.unlocked.as_mut().ok_or_else(ApiError::locked)?;
        let result = change(&mut vault.data)?;
        match vault::save(&self.path, vault) {
            Ok(legacy_copy) => report_upgrade(legacy_copy),
            Err(e) => {
                self.lock();
                return Err(ApiError {
                    status: 500,
                    message: format!("{e}; vault locked again, reopen it to check its contents"),
                });
            }
        }
        Ok(result)
    }
}

/// The file names of the old copies, to show after a password change. The change has already
/// happened, so a folder that cannot be listed is only reported in the terminal.
fn old_copy_names(path: &Path) -> Vec<String> {
    match vault::old_copies(path) {
        Ok(copies) => copies
            .iter()
            .filter_map(|copy| copy.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect(),
        Err(e) => {
            eprintln!("Warning: {e}.");
            Vec::new()
        }
    }
}

/// The server runs in the user's terminal, so a failure to clear the clipboard is reported there.
fn report_clear(result: Result<bool, String>) {
    if let Err(e) = result {
        eprintln!("Warning: {e}. Clear the clipboard yourself.");
    }
}

/// Also reported in the terminal: the page has no place for it, and it only happens once.
fn report_upgrade(legacy_copy: Option<PathBuf>) {
    if let Some(copy) = legacy_copy {
        eprintln!("{}", vault::upgrade_notice(&copy));
    }
}

fn list_entries(data: &VaultData, query: &str) -> Value {
    let entries: Vec<Value> = data
        .search(query)
        .into_iter()
        .map(|e| json!({ "name": e.name, "service": e.service, "username": e.username, "url": e.url, "icon": e.icon }))
        .collect();
    json!({ "entries": entries })
}

fn entry_details(data: &VaultData, name: &str) -> Result<Value, VaultError> {
    let e = &data.entries[data.position(name)?];
    Ok(json!({
        "name": e.name,
        "service": e.service,
        "username": e.username,
        "email": e.email,
        "url": e.url,
        "notes": e.notes,
        "icon": e.icon,
        "has_password": !e.password.is_empty(),
        "has_pin": !e.pin.is_empty(),
        "has_key": !e.secret_key.is_empty(),
        "created": clock::format_utc(e.created_at),
        "updated": clock::format_utc(e.updated_at),
    }))
}

fn add_entry(data: &mut VaultData, request: AddRequest) -> Result<Value, VaultError> {
    let name = request.name.trim().to_string();
    let secret_key = Zeroizing::new(request.secret_key);
    let mut entry = Entry::new(
        name.clone(),
        &request.service,
        request.username,
        Zeroizing::new(request.password),
        request.url,
        request.notes,
        clock::now_unix(),
    );
    entry.email = request.email.trim().to_string();
    entry.set_pin(Zeroizing::new(request.pin));
    entry.set_secret_key(&secret_key);
    entry.icon = request.icon;
    data.add(entry)?;
    Ok(json!({ "name": name }))
}

/// What `update` should do with one secret: `None` keeps it, an empty value removes it.
fn secret_change(
    new: Option<String>,
    clear: bool,
) -> Result<Option<Zeroizing<String>>, VaultError> {
    let new = new.filter(|value| !value.is_empty()).map(Zeroizing::new);
    match (new, clear) {
        (Some(_), true) => Err(VaultError::InvalidEntry(
            "give a new value or ask to remove it, not both",
        )),
        (None, true) => Ok(Some(Zeroizing::default())),
        (new, false) => Ok(new),
    }
}

fn edit_entry(data: &mut VaultData, request: EditRequest) -> Result<Value, VaultError> {
    let changes = Changes {
        rename: request.rename,
        service: request.service,
        username: request.username,
        email: request.email,
        url: request.url,
        notes: request.notes,
        password: secret_change(request.password, request.clear_password)?,
        pin: secret_change(request.pin, request.clear_pin)?,
        secret_key: secret_change(request.secret_key, request.clear_secret_key)?,
        icon: request.icon,
    };
    let entry = data.update(&request.name, changes, clock::now_unix())?;
    Ok(json!({ "name": entry.name }))
}

fn generate(request: &GenerateRequest) -> Result<Value, ApiError> {
    let (password, bits) = if request.pin {
        let bits = generator::entropy_bits(10, request.length);
        (generator::generate_pin(request.length)?, bits)
    } else {
        let config = Config {
            length: request.length,
            lower: request.lower,
            upper: request.upper,
            digits: request.digits,
            symbols: request.symbols,
            no_ambiguous: false,
            hiragana: request.hiragana,
            katakana: request.katakana,
            kanji: request.kanji,
        };
        let bits = generator::entropy_bits(generator::pool_size(&config)?, request.length);
        (generator::generate(&config)?, bits)
    };
    Ok(json!({
        "password": password.as_str(),
        "bits": bits.round(),
        "label": generator::strength_label(bits),
    }))
}

#[cfg(test)]
mod tests;
