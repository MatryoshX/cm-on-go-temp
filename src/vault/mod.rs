// Modul vault: file terenkripsi tempat credential disimpan (CP2: kerangka + enkripsi).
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
mod format;
mod storage;

pub use crypto::calibrate;
pub use format::{KdfParams, VERSION as FORMAT_VERSION};

use crate::clock;
use format::{Header, HEADER_LEN, NONCE_LEN, SALT_LEN};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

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
                write!(f, "vault sudah ada: {} (tidak ditimpa)", path.display())
            }
            Self::InvalidFormat(sebab) => write!(f, "file vault tidak valid: {sebab}"),
            Self::UnsupportedVersion(v) => write!(
                f,
                "versi format vault {v} tidak didukung (program ini memahami versi {FORMAT_VERSION})"
            ),
            Self::WrongPasswordOrCorrupt => {
                write!(f, "master password salah, atau file vault rusak/diubah")
            }
        }
    }
}

impl From<VaultError> for String {
    fn from(e: VaultError) -> String {
        e.to_string()
    }
}

/// Isi vault yang dienkripsi. CP3 menambahkan daftar entri di sini.
#[derive(Serialize, Deserialize)]
pub struct VaultData {
    pub created_at: u64,
}

pub struct Vault {
    pub params: KdfParams,
    pub data: VaultData,
}

/// Membuat file vault baru. Tidak pernah menimpa vault yang sudah ada.
pub fn create(path: &Path, password: &str, params: KdfParams) -> Result<(), VaultError> {
    if path.exists() {
        return Err(VaultError::AlreadyExists(path.to_path_buf()));
    }
    let data = VaultData {
        created_at: clock::now_unix(),
    };
    storage::write_atomic(path, &seal(&data, password, params)?)
}

pub fn open(path: &Path, password: &str) -> Result<Vault, VaultError> {
    let bytes = std::fs::read(path).map_err(|e| match e.kind() {
        ErrorKind::NotFound => VaultError::NotFound(path.to_path_buf()),
        _ => storage::io_error("membaca vault")(e),
    })?;
    unseal(&bytes, password)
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
    let json = serde_json::to_vec(data).map_err(|e| VaultError::Crypto(e.to_string()))?;
    let json = Zeroizing::new(json);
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
mod tests {
    use super::*;

    // Parameter kecil supaya tes cepat; parameter nyata diukur oleh `calibrate`.
    const FAST: KdfParams = KdfParams {
        memory_kib: 64,
        iterations: 1,
        parallelism: 1,
    };
    const PASSWORD: &str = "uji-coba-tes-12345";

    fn sealed() -> Vec<u8> {
        let data = VaultData {
            created_at: 1_700_000_000,
        };
        seal(&data, PASSWORD, FAST).unwrap()
    }

    #[test]
    fn buka_dengan_password_benar() {
        let vault = unseal(&sealed(), PASSWORD).unwrap();
        assert_eq!(vault.data.created_at, 1_700_000_000);
        assert_eq!(vault.params.iterations, 1);
    }

    #[test]
    fn password_salah_ditolak() {
        let hasil = unseal(&sealed(), "uji-coba-tes-12346");
        assert!(matches!(hasil, Err(VaultError::WrongPasswordOrCorrupt)));
    }

    #[test]
    fn mengubah_satu_byte_mana_pun_ditolak() {
        let asli = sealed();
        for i in 0..asli.len() {
            let mut rusak = asli.clone();
            rusak[i] ^= 0x01;
            assert!(unseal(&rusak, PASSWORD).is_err(), "byte ke-{i} lolos");
        }
    }

    #[test]
    fn file_terpotong_atau_ditambah_ditolak() {
        let asli = sealed();
        for panjang in 0..asli.len() {
            assert!(
                unseal(&asli[..panjang], PASSWORD).is_err(),
                "{panjang} byte lolos"
            );
        }
        let mut lebih = asli;
        lebih.push(0);
        assert!(unseal(&lebih, PASSWORD).is_err());
    }

    #[test]
    fn header_yang_diubah_ditolak_walau_masih_valid() {
        // Iterasi 1 -> 2 masih parameter sah, tapi header berbeda dari yang dienkripsi.
        let mut rusak = sealed();
        rusak[14] = 2;
        assert!(matches!(
            unseal(&rusak, PASSWORD),
            Err(VaultError::WrongPasswordOrCorrupt)
        ));
    }

    #[test]
    fn dua_vault_dengan_isi_sama_berbeda_di_disk() {
        assert_ne!(sealed(), sealed());
    }

    #[test]
    fn buat_lalu_buka_dari_file() {
        let dir = storage::scratch_dir("vault");
        let path = dir.join("vault.cmv");

        assert!(matches!(
            open(&path, PASSWORD),
            Err(VaultError::NotFound(_))
        ));
        create(&path, PASSWORD, FAST).unwrap();
        assert!(open(&path, PASSWORD).is_ok());
        assert!(matches!(
            create(&path, PASSWORD, FAST),
            Err(VaultError::AlreadyExists(_))
        ));
        assert!(open(&path, "salah-salah-salah").is_err());

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
