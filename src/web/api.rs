// The JSON API for the web UI: translates each endpoint into a call on the application layer
// (`app::Session`) and its result back into JSON. No rules live here. This module knows nothing
// about HTTP requests (that is mod.rs's job); its input is only the endpoint name and the JSON
// body, so it can be tested directly.
//
// About secrets:
// - Entry lists and details never contain the password, the PIN, or the secret key; they only
//   say whether there is one. Each leaves through its own endpoint (`/api/password`, `/api/pin`,
//   `/api/secret-key`) or through `/api/copy`, on explicit request.
// - Error messages never contain the request content (serde messages can include the value).

use crate::app::{self, AppError, EntryEdit, ErrorKind, NewEntry, Secret, SecretEdit, Session};
use crate::base64;
use crate::clock;
use crate::generator::Config;
use crate::install;
use crate::master_password;
use crate::settings::Theme;
use crate::vault::Entry;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use zeroize::Zeroizing;

/// The answer to one API call. `quit` means the server must stop after answering.
pub struct Reply {
    pub status: u16,
    pub body: Value,
    pub quit: bool,
}

/// The HTTP status the page expects for each kind of problem.
fn status_of(kind: ErrorKind) -> u16 {
    match kind {
        ErrorKind::Invalid => 400,
        ErrorKind::Denied => 401,
        ErrorKind::NotFound => 404,
        ErrorKind::Conflict => 409,
        ErrorKind::Throttled => 429,
        ErrorKind::Failed => 500,
    }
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
#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case")]
enum Field {
    #[default]
    Password,
    Pin,
    SecretKey,
}

impl From<Field> for Secret {
    fn from(field: Field) -> Self {
        match field {
            Field::Password => Secret::Password,
            Field::Pin => Secret::Pin,
            Field::SecretKey => Secret::Key,
        }
    }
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
    /// An entry needs at least one of password, PIN, and secret key (checked by the vault).
    #[serde(default)]
    password: String,
    #[serde(default)]
    pin: String,
    #[serde(default)]
    secret_key: String,
    #[serde(default)]
    icon: String,
}

impl From<AddRequest> for NewEntry {
    fn from(r: AddRequest) -> Self {
        Self {
            name: r.name,
            service: r.service,
            username: r.username,
            email: r.email,
            url: r.url,
            notes: r.notes,
            password: Zeroizing::new(r.password),
            pin: Zeroizing::new(r.pin),
            secret_key: Zeroizing::new(r.secret_key),
            icon: r.icon,
        }
    }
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

fn secret_edit(value: Option<String>, clear: bool) -> SecretEdit {
    SecretEdit {
        value: Zeroizing::new(value.unwrap_or_default()),
        clear,
    }
}

impl From<EditRequest> for EntryEdit {
    fn from(r: EditRequest) -> Self {
        Self {
            rename: r.rename,
            service: r.service,
            username: r.username,
            email: r.email,
            url: r.url,
            notes: r.notes,
            password: secret_edit(r.password, r.clear_password),
            pin: secret_edit(r.pin, r.clear_pin),
            secret_key: secret_edit(r.secret_key, r.clear_secret_key),
            icon: r.icon,
        }
    }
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

fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, AppError> {
    serde_json::from_slice(body).map_err(|_| invalid_request())
}

fn invalid_request() -> AppError {
    AppError::invalid("invalid request")
}

pub fn handle(session: &mut Session, endpoint: &str, body: &[u8]) -> Reply {
    match dispatch(session, endpoint, body) {
        Ok(body) => Reply {
            status: 200,
            body,
            quit: endpoint == "/api/quit",
        },
        Err(e) => Reply {
            status: status_of(e.kind),
            body: json!({ "error": e.message }),
            quit: false,
        },
    }
}

fn dispatch(session: &mut Session, endpoint: &str, body: &[u8]) -> Result<Value, AppError> {
    match endpoint {
        "/api/status" => Ok(json!({ "exists": session.vault_exists() })),
        "/api/settings" => Ok(json!({ "theme": session.theme() })),
        "/api/theme" => {
            let request: ThemeRequest = parse(body)?;
            session.set_theme(request.theme)?;
            Ok(json!({ "theme": request.theme }))
        }
        "/api/create" => {
            let password = password_from(body)?;
            let count = session.create(&password)?;
            Ok(opened(session, count))
        }
        "/api/unlock" => {
            let password = password_from(body)?;
            let count = session.unlock(&password)?;
            Ok(opened(session, count))
        }
        "/api/generate" => generate(&parse(body)?),
        "/api/passphrase" => Ok(json!({ "passphrase": master_password::passphrase().as_str() })),
        "/api/quit" => {
            session.lock();
            Ok(json!({}))
        }
        "/api/copy" => copy(session, parse(body)?),
        "/api/qr" => {
            let request: NameRequest = parse(body)?;
            let (width, dark) = session.password_qr(&request.name)?;
            Ok(json!({ "width": width, "dark": dark }))
        }
        "/api/entries" => {
            let request: QueryRequest = parse(body)?;
            Ok(list_entries(&session.entries(&request.query)?))
        }
        "/api/entry" => {
            let request: NameRequest = parse(body)?;
            Ok(entry_details(session.entry(&request.name)?))
        }
        "/api/password" => {
            let request: NameRequest = parse(body)?;
            Ok(json!({ "password": session.secret(&request.name, Secret::Password)? }))
        }
        "/api/pin" => {
            let request: NameRequest = parse(body)?;
            Ok(json!({ "pin": session.secret(&request.name, Secret::Pin)? }))
        }
        "/api/secret-key" => {
            let request: NameRequest = parse(body)?;
            Ok(json!({ "secret_key": session.secret(&request.name, Secret::Key)? }))
        }
        "/api/passwd" => {
            let request: PasswdRequest = parse(body)?;
            let (current, new) = (Zeroizing::new(request.current), Zeroizing::new(request.new));
            Ok(json!({ "old_copies": session.change_password(&current, &new)? }))
        }
        "/api/delete-old-copies" => Ok(json!({ "deleted": session.delete_old_copies()? })),
        "/api/backup" => {
            let (file, entries) = session.backup()?;
            Ok(json!({ "file": base64::encode(&file), "entries": entries }))
        }
        "/api/restore" => restore(session, parse(body)?),
        "/api/install" => {
            let request: InstallRequest = parse(body)?;
            Ok(installed(&session.install(&request.target)?))
        }
        "/api/add" => {
            let request: AddRequest = parse(body)?;
            Ok(json!({ "name": session.add(request.into())? }))
        }
        "/api/edit" => {
            let request: EditRequest = parse(body)?;
            let name = request.name.clone();
            Ok(json!({ "name": session.edit(&name, request.into())? }))
        }
        "/api/delete" => {
            let request: NameRequest = parse(body)?;
            session.delete(&request.name)?;
            Ok(json!({}))
        }
        _ => Err(AppError::new(ErrorKind::NotFound, "unknown endpoint")),
    }
}

fn password_from(body: &[u8]) -> Result<Zeroizing<String>, AppError> {
    let request: PasswordRequest = parse(body)?;
    Ok(Zeroizing::new(request.password))
}

/// The reply after the vault was opened. The idle limit lets the page clear its screen too.
fn opened(session: &Session, count: usize) -> Value {
    json!({ "count": count, "idle_seconds": session.idle().as_secs() })
}

/// Copies through the program (not through the browser), so the automatic clearing applies.
fn copy(session: &mut Session, request: CopyRequest) -> Result<Value, AppError> {
    match (request.name, request.text) {
        (Some(name), None) => session.copy_secret(&name, request.field.into())?,
        (None, Some(text)) => session.copy_text(&Zeroizing::new(text))?,
        _ => {
            session.check_unlocked()?;
            return Err(invalid_request());
        }
    }
    Ok(json!({ "clear_seconds": session.clear_after().as_secs() }))
}

fn restore(session: &mut Session, request: RestoreRequest) -> Result<Value, AppError> {
    // Asked first, so that a locked vault is reported before anything about the file.
    session.check_open_or_new()?;
    let password = Zeroizing::new(request.password);
    let file = base64::decode(&request.file).ok_or_else(invalid_request)?;
    let restored = session.restore(&file, &password)?;
    let mut reply = opened(session, restored.entries);
    reply["kept"] = json!(restored.kept.map(|path| path.display().to_string()));
    Ok(reply)
}

fn installed(done: &install::Installed) -> Value {
    json!({
        "program": install::display_path(&done.program),
        "replaced": done.replaced,
        "kilobytes": done.kilobytes,
        "vault": install::display_path(&done.vault),
        "vault_found": done.vault_found,
        "old_copy": done.old_copy,
    })
}

fn list_entries(entries: &[&Entry]) -> Value {
    let entries: Vec<Value> = entries
        .iter()
        .map(|e| json!({ "name": e.name, "service": e.service, "username": e.username, "url": e.url, "icon": e.icon }))
        .collect();
    json!({ "entries": entries })
}

fn entry_details(e: &Entry) -> Value {
    json!({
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
    })
}

fn generate(request: &GenerateRequest) -> Result<Value, AppError> {
    let generated = if request.pin {
        app::generate_pin(request.length)?
    } else {
        app::generate_password(&Config {
            length: request.length,
            lower: request.lower,
            upper: request.upper,
            digits: request.digits,
            symbols: request.symbols,
            no_ambiguous: false,
            hiragana: request.hiragana,
            katakana: request.katakana,
            kanji: request.kanji,
            kanji_count: None,
        })?
    };
    Ok(json!({
        "password": generated.value.as_str(),
        "bits": generated.bits.round(),
        "label": generated.label,
    }))
}

#[cfg(test)]
mod tests;
