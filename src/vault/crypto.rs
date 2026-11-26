// Kriptografi vault. Semua algoritma berasal dari pustaka standar (RustCrypto);
// tidak ada algoritma buatan sendiri.
//
// - Argon2id mengubah master password + salt menjadi kunci 32 byte (sengaja lambat).
// - XChaCha20-Poly1305 mengenkripsi data sekaligus memastikan data (dan header
//   yang dipakai sebagai AAD) tidak diubah.

use super::format::{KdfParams, NONCE_LEN, SALT_LEN};
use super::VaultError;
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const KEY_LEN: usize = 32;

/// Kunci enkripsi; otomatis ditimpa nol saat sudah tidak dipakai.
pub type Key = Zeroizing<[u8; KEY_LEN]>;

// Pengukuran memakai memori tetap 64 MiB.
const CALIBRATION_MEMORY_KIB: u32 = 65_536;
const MIN_ITERATIONS: u32 = 2;
const MAX_ITERATIONS: u32 = 50;

pub fn derive_key(
    password: &str,
    salt: &[u8; SALT_LEN],
    params: &KdfParams,
) -> Result<Key, VaultError> {
    let argon_params = Params::new(
        params.memory_kib,
        params.iterations,
        params.parallelism,
        Some(KEY_LEN),
    )
    .map_err(|e| VaultError::Crypto(e.to_string()))?;
    let mut key: Key = Zeroizing::new([0u8; KEY_LEN]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, argon_params)
        .hash_password_into(password.as_bytes(), salt, &mut *key)
        .map_err(|e| VaultError::Crypto(e.to_string()))?;
    Ok(key)
}

/// Mengukur komputer ini agar membuka vault memakan waktu mendekati `target`.
/// Memori tetap 64 MiB; yang disesuaikan jumlah iterasi. Dua tahap: tebakan kasar dari
/// 1 iterasi (biaya awal tetap membuatnya terlalu pesimis), lalu koreksi dari ukuran nyata.
pub fn calibrate(target: Duration) -> Result<KdfParams, VaultError> {
    let mut params = KdfParams {
        memory_kib: CALIBRATION_MEMORY_KIB,
        iterations: 1,
        parallelism: 1,
    };
    for _ in 0..2 {
        let start = Instant::now();
        derive_key("kalibrasi", &[0; SALT_LEN], &params)?;
        let elapsed = start.elapsed().as_secs_f64().max(0.001);
        params.iterations = (f64::from(params.iterations) * target.as_secs_f64() / elapsed)
            .round()
            .clamp(f64::from(MIN_ITERATIONS), f64::from(MAX_ITERATIONS))
            as u32;
    }
    Ok(params)
}

fn cipher(key: &Key) -> Result<XChaCha20Poly1305, VaultError> {
    XChaCha20Poly1305::new_from_slice(&key[..])
        .map_err(|_| VaultError::Crypto("panjang kunci tidak sesuai".to_string()))
}

pub fn encrypt(
    key: &Key,
    nonce: &[u8; NONCE_LEN],
    aad: &[u8],
    plaintext: &[u8],
) -> Result<Vec<u8>, VaultError> {
    cipher(key)?
        .encrypt(
            &XNonce::from(*nonce),
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|_| VaultError::Crypto("enkripsi gagal".to_string()))
}

/// Gagal bila kunci salah ATAU data/AAD berubah; keduanya sengaja tidak dibedakan.
pub fn decrypt(
    key: &Key,
    nonce: &[u8; NONCE_LEN],
    aad: &[u8],
    ciphertext: &[u8],
) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    cipher(key)?
        .decrypt(
            &XNonce::from(*nonce),
            Payload {
                msg: ciphertext,
                aad,
            },
        )
        .map(Zeroizing::new)
        .map_err(|_| VaultError::WrongPasswordOrCorrupt)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAST: KdfParams = KdfParams {
        memory_kib: 64,
        iterations: 1,
        parallelism: 1,
    };

    #[test]
    fn kunci_bergantung_pada_password_dan_salt() {
        let a = derive_key("satu", &[1; SALT_LEN], &FAST).unwrap();
        assert_eq!(*a, *derive_key("satu", &[1; SALT_LEN], &FAST).unwrap());
        assert_ne!(*a, *derive_key("dua", &[1; SALT_LEN], &FAST).unwrap());
        assert_ne!(*a, *derive_key("satu", &[2; SALT_LEN], &FAST).unwrap());
    }

    #[test]
    fn enkripsi_bolak_balik_dan_aad_wajib_sama() {
        let key = derive_key("pw", &[0; SALT_LEN], &FAST).unwrap();
        let nonce = [5; NONCE_LEN];
        let sealed = encrypt(&key, &nonce, b"header", b"rahasia").unwrap();
        assert_ne!(&sealed[..7], b"rahasia");
        assert_eq!(
            &**decrypt(&key, &nonce, b"header", &sealed).unwrap(),
            b"rahasia"
        );
        assert!(decrypt(&key, &nonce, b"headeR", &sealed).is_err());
    }

    #[test]
    fn kalibrasi_target_sangat_kecil_memakai_iterasi_minimum() {
        let params = calibrate(Duration::from_millis(1)).unwrap();
        assert_eq!(params.iterations, MIN_ITERATIONS);
        assert_eq!(params.memory_kib, CALIBRATION_MEMORY_KIB);
        assert!(params.validate().is_ok());
    }
}
