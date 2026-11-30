// API JSON untuk UI web: satu `Session` memegang vault yang terbuka dan melayani semua endpoint.
// Modul ini tidak tahu apa pun tentang HTTP (itu urusan mod.rs); inputnya hanya nama endpoint
// dan badan JSON, jadi bisa dites langsung.
//
// Logika vault (tambah/ubah/hapus/cari) memakai fungsi `VaultData` yang sama dengan CLI.
//
// Tentang rahasia:
// - Master password ditahan di memori selama vault terbuka, karena setiap simpan membuat salt
//   baru sehingga kunci Argon2id harus diturunkan ulang dari password (format vault tidak berubah).
// - Daftar dan detail entri tidak pernah memuat password; password hanya keluar lewat
//   `/api/password` atas permintaan eksplisit.
// - Pesan error tidak pernah memuat isi permintaan (pesan serde bisa menyertakan nilainya).

use crate::clipboard::Clipboard;
use crate::clock;
use crate::generator::{self, Config};
use crate::qr;
use crate::vault::{self, Changes, Entry, Vault, VaultData, VaultError, MIN_MASTER_PASSWORD_CHARS};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// Jawaban untuk satu panggilan API. `quit` berarti server harus berhenti setelah menjawab.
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
        Self::new(401, "vault terkunci")
    }
}

impl From<VaultError> for ApiError {
    fn from(e: VaultError) -> Self {
        let status = match e {
            VaultError::WrongPasswordOrCorrupt => 401,
            VaultError::EntryNotFound(_) => 404,
            VaultError::EntryExists(_) => 409,
            VaultError::InvalidEntry(_) => 400,
            VaultError::TooManyAttempts(_) => 429,
            _ => 500,
        };
        Self {
            status,
            message: e.to_string(),
        }
    }
}

/// Error dari generator (pengaturan yang tidak masuk akal) adalah kesalahan permintaan.
impl From<String> for ApiError {
    fn from(message: String) -> Self {
        Self {
            status: 400,
            message,
        }
    }
}

struct Unlocked {
    vault: Vault,
    password: Zeroizing<String>,
}

pub struct Session {
    path: PathBuf,
    unlocked: Option<Unlocked>,
    clipboard: Clipboard,
    idle: Duration,
}

#[derive(Deserialize)]
struct UnlockRequest {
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

/// Tepat satu dari `name` (password entri) atau `text` (misalnya hasil generator).
#[derive(Deserialize)]
struct CopyRequest {
    name: Option<String>,
    text: Option<String>,
}

#[derive(Deserialize)]
struct AddRequest {
    name: String,
    #[serde(default)]
    username: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    notes: String,
    password: String,
}

/// Bidang yang tidak dikirim tidak diubah; password kosong berarti tidak diganti.
#[derive(Deserialize)]
struct EditRequest {
    name: String,
    rename: Option<String>,
    username: Option<String>,
    url: Option<String>,
    notes: Option<String>,
    password: Option<String>,
}

#[derive(Deserialize)]
struct PasswdRequest {
    current: String,
    new: String,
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
    no_ambiguous: bool,
    #[serde(default)]
    group: usize,
}

fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, ApiError> {
    serde_json::from_slice(body).map_err(|_| ApiError::new(400, "permintaan tidak valid"))
}

impl Session {
    /// `idle` hanya diberitahukan ke halaman (agar ia ikut membersihkan layar); yang
    /// menghentikan server adalah loop di mod.rs.
    pub fn new(path: PathBuf, clipboard: Clipboard, idle: Duration) -> Self {
        Self {
            path,
            unlocked: None,
            clipboard,
            idle,
        }
    }

    /// Kapan clipboard harus dibersihkan berikutnya.
    pub fn clipboard_due(&self) -> Option<Instant> {
        self.clipboard.due()
    }

    /// Membersihkan clipboard bila waktunya sudah tiba.
    pub fn tick(&mut self, now: Instant) {
        report_clear(self.clipboard.clear_if_due(now));
    }

    /// Mengunci: vault dan master password dibuang (ditimpa nol), clipboard dibersihkan.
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
            "/api/unlock" => self.unlock(parse(body)?),
            "/api/generate" => generate(&parse(body)?),
            "/api/quit" => {
                self.lock();
                Ok(json!({}))
            }
            "/api/copy" => self.copy(parse(body)?),
            "/api/qr" => {
                let request: NameRequest = parse(body)?;
                let data = &self.open()?.vault.data;
                let (width, dark) =
                    qr::modules(&data.entries[data.position(&request.name)?].password)?;
                Ok(json!({ "width": width, "dark": dark }))
            }
            "/api/entries" => {
                let request: QueryRequest = parse(body)?;
                Ok(list_entries(&self.open()?.vault.data, &request.query))
            }
            "/api/entry" => {
                let request: NameRequest = parse(body)?;
                Ok(entry_details(&self.open()?.vault.data, &request.name)?)
            }
            "/api/password" => {
                let request: NameRequest = parse(body)?;
                let data = &self.open()?.vault.data;
                Ok(json!({ "password": data.entries[data.position(&request.name)?].password }))
            }
            "/api/passwd" => self.change_password(parse(body)?),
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
            _ => Err(ApiError::new(404, "endpoint tidak dikenal")),
        }
    }

    fn open(&self) -> Result<&Unlocked, ApiError> {
        self.unlocked.as_ref().ok_or_else(ApiError::locked)
    }

    fn unlock(&mut self, request: UnlockRequest) -> Result<Value, ApiError> {
        let password = Zeroizing::new(request.password);
        let vault = vault::open_throttled(&self.path, &password)?;
        let count = vault.data.entries.len();
        self.unlocked = Some(Unlocked { vault, password });
        Ok(json!({ "count": count, "idle_seconds": self.idle.as_secs() }))
    }

    /// Menyalin ke clipboard milik komputer ini lewat server (bukan lewat browser), supaya bisa
    /// dikecualikan dari riwayat/cloud clipboard dan dibersihkan otomatis.
    fn copy(&mut self, request: CopyRequest) -> Result<Value, ApiError> {
        let unlocked = self.unlocked.as_ref().ok_or_else(ApiError::locked)?;
        let secret = match (request.name, request.text) {
            (Some(name), None) => {
                let data = &unlocked.vault.data;
                Zeroizing::new(data.entries[data.position(&name)?].password.clone())
            }
            (None, Some(text)) => Zeroizing::new(text),
            _ => return Err(ApiError::new(400, "permintaan tidak valid")),
        };
        self.clipboard
            .copy(&secret, Instant::now())
            .map_err(|e| ApiError::new(500, &e))?;
        Ok(json!({ "clear_seconds": self.clipboard.clear_after().as_secs() }))
    }

    /// Mengganti master password. Password saat ini diminta lagi (seperti `cm passwd`) supaya
    /// orang yang kebetulan memakai browser yang sedang terbuka tidak bisa menggantinya.
    /// Bila penulisan gagal di tengah jalan, password yang ditahan bisa berbeda dari file,
    /// jadi sesi dikunci kembali.
    fn change_password(&mut self, request: PasswdRequest) -> Result<Value, ApiError> {
        let unlocked = self.unlocked.as_mut().ok_or_else(ApiError::locked)?;
        let (current, new) = (Zeroizing::new(request.current), Zeroizing::new(request.new));
        if *current != *unlocked.password {
            return Err(ApiError::new(401, "master password saat ini salah"));
        }
        if new.chars().count() < MIN_MASTER_PASSWORD_CHARS {
            return Err(ApiError::new(
                400,
                &format!("master password baru minimal {MIN_MASTER_PASSWORD_CHARS} karakter"),
            ));
        }
        if *new == *current {
            return Err(ApiError::new(
                400,
                "master password baru sama dengan yang lama",
            ));
        }
        if let Err(e) = vault::change_password(&self.path, &new, &unlocked.vault) {
            self.lock();
            return Err(ApiError {
                status: 500,
                message: format!("{e}; vault dikunci kembali, buka ulang untuk memeriksa isinya"),
            });
        }
        unlocked.password = new;
        Ok(json!({}))
    }

    /// Menerapkan `change` pada vault yang terbuka lalu menyimpannya ke disk.
    /// Bila menyimpan gagal, isi di memori bisa berbeda dari disk, jadi sesi dikunci kembali
    /// dan pengguna membuka ulang dari file.
    fn modify(
        &mut self,
        change: impl FnOnce(&mut VaultData) -> Result<Value, VaultError>,
    ) -> Result<Value, ApiError> {
        let unlocked = self.unlocked.as_mut().ok_or_else(ApiError::locked)?;
        let result = change(&mut unlocked.vault.data)?;
        if let Err(e) = vault::save(&self.path, &unlocked.password, &unlocked.vault) {
            self.lock();
            return Err(ApiError {
                status: 500,
                message: format!("{e}; vault dikunci kembali, buka ulang untuk memeriksa isinya"),
            });
        }
        Ok(result)
    }
}

/// Server berjalan di terminal pengguna, jadi kegagalan membersihkan clipboard dilaporkan di sana.
fn report_clear(result: Result<bool, String>) {
    if let Err(e) = result {
        eprintln!("Peringatan: {e}. Bersihkan clipboard sendiri.");
    }
}

fn list_entries(data: &VaultData, query: &str) -> Value {
    let entries: Vec<Value> = data
        .search(query)
        .into_iter()
        .map(|e| json!({ "name": e.name, "username": e.username, "url": e.url }))
        .collect();
    json!({ "entries": entries })
}

fn entry_details(data: &VaultData, name: &str) -> Result<Value, VaultError> {
    let e = &data.entries[data.position(name)?];
    Ok(json!({
        "name": e.name,
        "username": e.username,
        "url": e.url,
        "notes": e.notes,
        "created": clock::format_utc(e.created_at),
        "updated": clock::format_utc(e.updated_at),
    }))
}

fn add_entry(data: &mut VaultData, request: AddRequest) -> Result<Value, VaultError> {
    if request.password.is_empty() {
        return Err(VaultError::InvalidEntry("password tidak boleh kosong"));
    }
    let name = request.name.trim().to_string();
    data.add(Entry::new(
        name.clone(),
        request.username,
        Zeroizing::new(request.password),
        request.url,
        request.notes,
        clock::now_unix(),
    ))?;
    Ok(json!({ "name": name }))
}

fn edit_entry(data: &mut VaultData, request: EditRequest) -> Result<Value, VaultError> {
    let changes = Changes {
        rename: request.rename,
        username: request.username,
        url: request.url,
        notes: request.notes,
        password: request
            .password
            .filter(|p| !p.is_empty())
            .map(Zeroizing::new),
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
            no_ambiguous: request.no_ambiguous,
        };
        let bits = generator::entropy_bits(generator::pool_size(&config)?, request.length);
        (generator::generate(&config)?, bits)
    };
    Ok(json!({
        "password": password.as_str(),
        "display": generator::group(&password, request.group),
        "bits": bits.round(),
        "label": generator::strength_label(bits),
    }))
}

#[cfg(test)]
mod tests;
