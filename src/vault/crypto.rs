// Vault cryptography. All algorithms come from a standard library (RustCrypto); nothing is
// home-made.
//
// - Argon2id turns the master password + salt into a 32-byte key (the KEK, deliberately slow).
// - XChaCha20-Poly1305 encrypts the data with a random data key (the DEK), wraps the DEK with
//   the KEK, and also guarantees that the data (and the header, which is used as AAD) has not
//   been modified.

use super::format::{KdfParams, KEY_LEN, NONCE_LEN, SALT_LEN, WRAPPED_KEY_LEN};
use super::VaultError;
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use rand::rngs::OsRng;
use rand::RngCore;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// An encryption key; automatically overwritten with zeros when no longer used.
pub type Key = Zeroizing<[u8; KEY_LEN]>;

// Calibration uses a fixed 64 MiB of memory.
const CALIBRATION_MEMORY_KIB: u32 = 65_536;
const MIN_CALIBRATED_ITERATIONS: u32 = 2;
const MAX_CALIBRATED_ITERATIONS: u32 = 50;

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

/// A new random key from the operating system's random generator.
pub fn random_key() -> Key {
    let mut key: Key = Zeroizing::new([0u8; KEY_LEN]);
    OsRng.fill_bytes(&mut *key);
    key
}

/// Measures this computer so that unlocking the vault takes close to `target`.
/// Memory stays at 64 MiB; the iteration count is what gets adjusted. Two stages: a rough guess
/// from 1 iteration (the fixed startup cost makes it too pessimistic), then a correction from the
/// real size.
pub fn calibrate(target: Duration) -> Result<KdfParams, VaultError> {
    let mut params = KdfParams {
        memory_kib: CALIBRATION_MEMORY_KIB,
        iterations: 1,
        parallelism: 1,
    };
    for _ in 0..2 {
        let start = Instant::now();
        derive_key("calibration", &[0; SALT_LEN], &params)?;
        let elapsed = start.elapsed().as_secs_f64().max(0.001);
        params.iterations = (f64::from(params.iterations) * target.as_secs_f64() / elapsed)
            .round()
            .clamp(
                f64::from(MIN_CALIBRATED_ITERATIONS),
                f64::from(MAX_CALIBRATED_ITERATIONS),
            ) as u32;
    }
    Ok(params)
}

fn cipher(key: &Key) -> Result<XChaCha20Poly1305, VaultError> {
    XChaCha20Poly1305::new_from_slice(&key[..])
        .map_err(|_| VaultError::Crypto("key length mismatch".to_string()))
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
        .map_err(|_| VaultError::Crypto("encryption failed".to_string()))
}

/// Fails if the key is wrong OR the data/AAD changed; the two are deliberately not told apart.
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

/// Encrypts the data key `dek` with the key-encrypting key `kek`.
pub fn wrap_key(
    kek: &Key,
    nonce: &[u8; NONCE_LEN],
    aad: &[u8],
    dek: &Key,
) -> Result<[u8; WRAPPED_KEY_LEN], VaultError> {
    encrypt(kek, nonce, aad, &dek[..])?
        .try_into()
        .map_err(|_| VaultError::Crypto("wrapped key length mismatch".to_string()))
}

/// Reverses `wrap_key`. Fails like `decrypt` if the KEK is wrong or the header changed.
pub fn unwrap_key(
    kek: &Key,
    nonce: &[u8; NONCE_LEN],
    aad: &[u8],
    wrapped: &[u8; WRAPPED_KEY_LEN],
) -> Result<Key, VaultError> {
    let plain = decrypt(kek, nonce, aad, wrapped)?;
    let mut dek: Key = Zeroizing::new([0u8; KEY_LEN]);
    if plain.len() != KEY_LEN {
        return Err(VaultError::WrongPasswordOrCorrupt);
    }
    dek.copy_from_slice(&plain);
    Ok(dek)
}

#[cfg(test)]
mod tests;
