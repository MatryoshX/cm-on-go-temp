// Modul vault: file terenkripsi tempat credential disimpan (CP2: kerangka + enkripsi,
// CP3: daftar entri).
//
// Alur menyimpan : JSON isi vault -> dienkripsi dengan kunci dari Argon2id -> header + data
//                  -> ditulis atomik (storage.rs).
// Alur membuka   : baca header -> turunkan kunci dari master password -> dekripsi + periksa
//                  keaslian -> JSON.
//
// Konsep Rust yang muncul di sini: `enum` untuk error, `?` untuk meneruskan error,
// `Zeroizing<...>` untuk menimpa rahasia dengan nol saat variabelnya dibuang,
// dan serde (`Serialize`/`Deserialize`) untuk mengubah struct dari/ke JSON.

mod crypto;
mod entry;
mod format;
mod storage;
#[cfg(test)]
pub(crate) mod test_support;
mod throttle;

pub use crypto::calibrate;
pub use entry::{Changes, Entry};
pub use format::{KdfParams, VERSION as FORMAT_VERSION};
pub use throttle::check_delay;

use crate::clock;
use format::{Header, HEADER_LEN, NONCE_LEN, SALT_LEN};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

/// Panjang minimum master password baru (dipakai CLI dan UI web).
pub const MIN_MASTER_PASSWORD_CHARS: usize = 12;

#[derive(Debug)]
pub enum VaultError {
    Io(String),
    NotFound(PathBuf),
    AlreadyExists(PathBuf),
    InvalidFormat(&'static str),
    UnsupportedVersion(u16),
    /// Password salah dan file rusak/diubah memang tidak bisa dibedakan secara kriptografis.
    WrongPasswordOrCorrupt,
    Crypto(String),
    EntryNotFound(String),
    EntryExists(String),
    InvalidEntry(&'static str),
    /// Terlalu banyak master password salah berturut-turut; nilainya sisa jeda dalam detik.
    TooManyAttempts(u64),
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(pesan) | Self::Crypto(pesan) => write!(f, "{pesan}"),
            Self::NotFound(path) => write!(
                f,
                "vault tidak ditemukan: {} (buat dengan `cm init`)",
                path.display()
            ),
            Self::AlreadyExists(path) => {
                write!(f, "file sudah ada: {} (tidak ditimpa)", path.display())
            }
            Self::InvalidFormat(sebab) => write!(f, "file vault tidak valid: {sebab}"),
            Self::UnsupportedVersion(v) => write!(
                f,
                "versi format vault {v} tidak didukung (program ini memahami versi {FORMAT_VERSION})"
            ),
            Self::WrongPasswordOrCorrupt => {
                write!(f, "master password salah, atau file vault rusak/diubah")
            }
            Self::EntryNotFound(nama) => write!(f, "entri tidak ditemukan: {nama}"),
            Self::EntryExists(nama) => write!(f, "entri sudah ada: {nama}"),
            Self::InvalidEntry(sebab) => write!(f, "entri tidak valid: {sebab}"),
            Self::TooManyAttempts(detik) => write!(
                f,
                "terlalu banyak master password salah; coba lagi dalam {detik} detik"
            ),
        }
    }
}

impl VaultError {
    /// Pembungkus error I/O dengan keterangan aksi yang gagal, untuk dipakai di `map_err`.
    fn from_io(action: &'static str) -> impl Fn(std::io::Error) -> Self {
        move |e| Self::Io(format!("gagal {action}: {e}"))
    }
}

impl From<VaultError> for String {
    fn from(e: VaultError) -> String {
        e.to_string()
    }
}

/// Isi vault yang dienkripsi. `#[serde(default)]` membuat vault CP2 (hanya `created_at`)
/// tetap terbuka dengan daftar entri kosong, jadi format file tidak perlu naik versi.
#[derive(Serialize, Deserialize)]
pub struct VaultData {
    pub created_at: u64,
    #[serde(default)]
    pub entries: Vec<Entry>,
}

/// Vault yang berhasil dibuka: parameter Argon2id dari header dan isi yang sudah didekripsi.
pub struct Vault {
    pub params: KdfParams,
    pub data: VaultData,
}

/// Membuat file vault baru. Tidak pernah menimpa vault yang sudah ada.
/// `cm init` sudah memeriksa lebih dulu (supaya tidak meminta password dengan sia-sia);
/// pemeriksaan di sini adalah pengaman terakhir.
pub fn create(path: &Path, password: &str, params: KdfParams) -> Result<(), VaultError> {
    if path.exists() {
        return Err(VaultError::AlreadyExists(path.to_path_buf()));
    }
    let data = VaultData {
        created_at: clock::now_unix(),
        entries: Vec::new(),
    };
    storage::write_atomic(path, &seal(&data, password, params)?)
}

/// Membuka vault. Password salah dan file rusak/diubah menghasilkan error yang sama.
pub fn open(path: &Path, password: &str) -> Result<Vault, VaultError> {
    let bytes = std::fs::read(path).map_err(|e| match e.kind() {
        ErrorKind::NotFound => VaultError::NotFound(path.to_path_buf()),
        _ => VaultError::from_io("membaca vault")(e),
    })?;
    unseal(&bytes, password)
}

/// Seperti `open`, tetapi dengan jeda setelah master password salah berulang (lihat throttle.rs).
/// Berhasil membuka menghapus hitungan salah; hanya password salah/file rusak yang menambahnya.
pub fn open_throttled(path: &Path, password: &str) -> Result<Vault, VaultError> {
    throttle::check_delay(path)?;
    let result = open(path, password);
    match &result {
        Ok(_) => throttle::reset(path),
        Err(VaultError::WrongPasswordOrCorrupt) => throttle::record_failure(path),
        Err(_) => {}
    }
    result
}

/// Menyimpan isi vault yang sudah diubah, dengan master password dan parameter yang sama.
pub fn save(path: &Path, password: &str, vault: &Vault) -> Result<(), VaultError> {
    storage::write_atomic(path, &seal(&vault.data, password, vault.params)?)
}

/// Menyimpan vault dengan master password baru. `.bak` ditulis ulang karena `write_atomic`
/// menyalin versi lama ke sana, dan versi lama itu masih bisa dibuka dengan password lama.
pub fn change_password(path: &Path, new_password: &str, vault: &Vault) -> Result<(), VaultError> {
    save(path, new_password, vault)?;
    storage::refresh_backup(path)
}

/// Menulis salinan terenkripsi vault ke `path` dengan password export tersendiri. Formatnya sama
/// dengan file vault (versi, header, Argon2id, XChaCha20-Poly1305), jadi bisa dibuka dengan
/// `open` dan tidak ada kripto atau format baru. Tidak pernah menimpa file yang sudah ada.
pub fn export(path: &Path, export_password: &str, vault: &Vault) -> Result<(), VaultError> {
    if path.exists() {
        return Err(VaultError::AlreadyExists(path.to_path_buf()));
    }
    storage::write_atomic(path, &seal(&vault.data, export_password, vault.params)?)
}

/// Salt dan nonce dibuat baru setiap kali menyimpan.
fn seal(data: &VaultData, password: &str, params: KdfParams) -> Result<Vec<u8>, VaultError> {
    params.validate()?;
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce);
    let header = Header {
        params,
        salt,
        nonce,
    }
    .to_bytes();

    let key = crypto::derive_key(password, &salt, &params)?;
    let json =
        Zeroizing::new(serde_json::to_vec(data).map_err(|e| VaultError::Crypto(e.to_string()))?);
    // Header dipakai sebagai AAD: ikut diautentikasi walau tidak dienkripsi.
    let ciphertext = crypto::encrypt(&key, &nonce, &header, &json)?;

    let mut file = header.to_vec();
    file.extend_from_slice(&ciphertext);
    Ok(file)
}

fn unseal(bytes: &[u8], password: &str) -> Result<Vault, VaultError> {
    let header = Header::parse(bytes)?;
    let (aad, ciphertext) = bytes.split_at(HEADER_LEN);
    let key = crypto::derive_key(password, &header.salt, &header.params)?;
    let json = crypto::decrypt(&key, &header.nonce, aad, ciphertext)?;
    let data = serde_json::from_slice(&json)
        .map_err(|_| VaultError::InvalidFormat("isi vault tidak bisa dibaca"))?;
    Ok(Vault {
        params: header.params,
        data,
    })
}

#[cfg(test)]
mod tests;
