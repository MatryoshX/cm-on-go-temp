// Vault file formats. The program writes version 4 and can still read versions 1 to 3.
//
// Version 4 = fixed 134-byte header + encrypted data. The data is encrypted with a random data
// key (DEK); the DEK is stored in the header, wrapped (encrypted) with a key derived from the
// master password (KEK, Argon2id):
//
//   byte   0..8    marker "CMVAULT\0" (magic)
//   byte   8..10   format version (u16)
//   byte  10..14   Argon2id: memory in KiB (u32)
//   byte  14..18   Argon2id: iteration count (u32)
//   byte  18..22   Argon2id: parallelism (u32)
//   byte  22..38   salt for the KEK (16 random bytes)
//   byte  38..62   nonce used to wrap the DEK (24 random bytes)
//   byte  62..110  the wrapped DEK (32 bytes + 16-byte authentication tag)
//   byte 110..134  nonce used to encrypt the data (24 random bytes)
//   byte 134..     encrypted JSON + 16-byte authentication tag
//
// Versions 2 and 3 (read only) have exactly the same layout; the newer versions only add entry
// fields inside the encrypted JSON (3: `secret_key` and `icon`; 4: `email` and `pin`). The
// version number is part of what the wrapped DEK authenticates, so an older file cannot simply
// be relabelled: opening it makes a new wrapped DEK (see `unseal` in mod.rs). A program that
// only knows an older version rejects a newer file instead of silently dropping the new fields
// when it saves.
//
// Version 1 (read only) has the first 62 bytes in the same places, but byte 38..62 is the data
// nonce, there is no wrapped DEK, and the encrypted JSON starts at byte 62: the key derived
// from the master password encrypted the data directly.
//
// All numbers are little-endian. The wrapped DEK is authenticated with the header bytes before
// it as AAD, and the data is authenticated with the whole header as AAD (see mod.rs), so
// changing even one byte of the header makes the vault get rejected.

use super::VaultError;

pub const VERSION: u16 = 4;
const OLDEST_WRAPPED_VERSION: u16 = 2;
pub const KEY_LEN: usize = 32;
pub const SALT_LEN: usize = 16;
pub const NONCE_LEN: usize = 24;
pub const HEADER_LEN: usize = AT_DATA_NONCE + NONCE_LEN;
pub const LEGACY_HEADER_LEN: usize = AT_NONCE + NONCE_LEN;
pub const WRAPPED_KEY_LEN: usize = KEY_LEN + TAG_LEN;

const LEGACY_VERSION: u16 = 1;
const MAGIC: &[u8; 8] = b"CMVAULT\0";
const TAG_LEN: usize = 16;

// Position of each header field; each follows the previous one.
const AT_VERSION: usize = MAGIC.len();
const AT_MEMORY: usize = AT_VERSION + 2;
const AT_ITERATIONS: usize = AT_MEMORY + 4;
const AT_PARALLELISM: usize = AT_ITERATIONS + 4;
const AT_SALT: usize = AT_PARALLELISM + 4;
const AT_NONCE: usize = AT_SALT + SALT_LEN;
const AT_WRAPPED_KEY: usize = AT_NONCE + NONCE_LEN;
const AT_DATA_NONCE: usize = AT_WRAPPED_KEY + WRAPPED_KEY_LEN;

// Upper bounds protect against a file crafted to make the program exhaust memory or time.
const MAX_MEMORY_KIB: u32 = 262_144; // 256 MiB
const MAX_ITERATIONS: u32 = 100;
const MAX_PARALLELISM: u32 = 8;

/// Argon2id parameters. Stored in the header so the vault can still be opened even if the
/// program's defaults change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KdfParams {
    pub memory_kib: u32,
    pub iterations: u32,
    pub parallelism: u32,
}

impl KdfParams {
    /// These parameters, but with memory and iterations never below those of `floor`.
    pub fn at_least(self, floor: Self) -> Self {
        Self {
            memory_kib: self.memory_kib.max(floor.memory_kib),
            iterations: self.iterations.max(floor.iterations),
            ..self
        }
    }

    pub fn validate(&self) -> Result<(), VaultError> {
        let ok = (1..=MAX_ITERATIONS).contains(&self.iterations)
            && (1..=MAX_PARALLELISM).contains(&self.parallelism)
            && (8 * self.parallelism..=MAX_MEMORY_KIB).contains(&self.memory_kib);
        if ok {
            Ok(())
        } else {
            Err(VaultError::InvalidFormat(
                "Argon2id parameters out of range",
            ))
        }
    }
}

/// The header of a version 4 file (versions 2 and 3 look the same).
pub struct Header {
    pub params: KdfParams,
    pub salt: [u8; SALT_LEN],
    pub wrap_nonce: [u8; NONCE_LEN],
    pub wrapped_key: [u8; WRAPPED_KEY_LEN],
    pub data_nonce: [u8; NONCE_LEN],
}

/// The header of a version 1 file.
pub struct LegacyHeader {
    pub params: KdfParams,
    pub salt: [u8; SALT_LEN],
    pub nonce: [u8; NONCE_LEN],
}

pub enum Parsed {
    Current(Header),
    /// Versions 2 and 3, with their number.
    Previous(u16, Header),
    Legacy(LegacyHeader),
}

impl Header {
    /// The header bytes before the wrapped DEK: what authenticates the wrapped DEK. It is a
    /// separate function because the DEK has to be wrapped before the whole header exists.
    /// `version` is the version written in those bytes (a file of an older version has to be
    /// unwrapped with its own).
    pub fn wrap_aad(
        version: u16,
        params: &KdfParams,
        salt: &[u8; SALT_LEN],
        wrap_nonce: &[u8; NONCE_LEN],
    ) -> [u8; AT_WRAPPED_KEY] {
        let mut out = [0u8; AT_WRAPPED_KEY];
        out[..MAGIC.len()].copy_from_slice(MAGIC);
        out[AT_VERSION..AT_MEMORY].copy_from_slice(&version.to_le_bytes());
        out[AT_MEMORY..AT_ITERATIONS].copy_from_slice(&params.memory_kib.to_le_bytes());
        out[AT_ITERATIONS..AT_PARALLELISM].copy_from_slice(&params.iterations.to_le_bytes());
        out[AT_PARALLELISM..AT_SALT].copy_from_slice(&params.parallelism.to_le_bytes());
        out[AT_SALT..AT_NONCE].copy_from_slice(salt);
        out[AT_NONCE..].copy_from_slice(wrap_nonce);
        out
    }

    pub fn to_bytes(&self) -> [u8; HEADER_LEN] {
        let mut out = [0u8; HEADER_LEN];
        out[..AT_WRAPPED_KEY].copy_from_slice(&Self::wrap_aad(
            VERSION,
            &self.params,
            &self.salt,
            &self.wrap_nonce,
        ));
        out[AT_WRAPPED_KEY..AT_DATA_NONCE].copy_from_slice(&self.wrapped_key);
        out[AT_DATA_NONCE..].copy_from_slice(&self.data_nonce);
        out
    }
}

/// Reads and checks the header (of any known version) from the whole file contents.
pub fn parse(file: &[u8]) -> Result<Parsed, VaultError> {
    if !file.starts_with(MAGIC) {
        return Err(VaultError::InvalidFormat("not a cm vault file"));
    }
    let truncated = VaultError::InvalidFormat("vault file is truncated");
    if file.len() < AT_MEMORY {
        return Err(truncated);
    }
    let version = u16::from_le_bytes(array_at(file, AT_VERSION));
    let header_len = match version {
        OLDEST_WRAPPED_VERSION..=VERSION => HEADER_LEN,
        LEGACY_VERSION => LEGACY_HEADER_LEN,
        other => return Err(VaultError::UnsupportedVersion(other)),
    };
    if file.len() < header_len + TAG_LEN {
        return Err(truncated);
    }
    let params = KdfParams {
        memory_kib: u32::from_le_bytes(array_at(file, AT_MEMORY)),
        iterations: u32::from_le_bytes(array_at(file, AT_ITERATIONS)),
        parallelism: u32::from_le_bytes(array_at(file, AT_PARALLELISM)),
    };
    params.validate()?;
    let salt = array_at(file, AT_SALT);
    let nonce = array_at(file, AT_NONCE);
    if version == LEGACY_VERSION {
        return Ok(Parsed::Legacy(LegacyHeader {
            params,
            salt,
            nonce,
        }));
    }
    let header = Header {
        params,
        salt,
        wrap_nonce: nonce,
        wrapped_key: array_at(file, AT_WRAPPED_KEY),
        data_nonce: array_at(file, AT_DATA_NONCE),
    };
    Ok(if version == VERSION {
        Parsed::Current(header)
    } else {
        Parsed::Previous(version, header)
    })
}

/// The version of `file` if it is a valid vault of an older version than this program writes
/// (used to keep a copy before the first migrating save).
pub fn older_version(file: &[u8]) -> Option<u16> {
    match parse(file) {
        Ok(Parsed::Legacy(_)) => Some(LEGACY_VERSION),
        Ok(Parsed::Previous(version, _)) => Some(version),
        _ => None,
    }
}

/// `N` bytes starting at `at`; the caller has already checked that the file is long enough.
fn array_at<const N: usize>(bytes: &[u8], at: usize) -> [u8; N] {
    let mut out = [0u8; N];
    out.copy_from_slice(&bytes[at..at + N]);
    out
}

#[cfg(test)]
mod tests;
