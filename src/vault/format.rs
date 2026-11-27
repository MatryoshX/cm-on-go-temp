// Format file vault, versi 1. File = header tetap 62 byte + data terenkripsi:
//
//   byte  0..8   penanda "CMVAULT\0" (magic)
//   byte  8..10  versi format (u16)
//   byte 10..14  Argon2id: memori dalam KiB (u32)
//   byte 14..18  Argon2id: jumlah iterasi (u32)
//   byte 18..22  Argon2id: paralelisme (u32)
//   byte 22..38  salt (16 byte acak)
//   byte 38..62  nonce (24 byte acak)
//   byte 62..    JSON terenkripsi + 16 byte tag autentikasi
//
// Seluruh angka ditulis little-endian. Header ikut diautentikasi sebagai AAD
// (lihat mod.rs), jadi mengubah satu byte pun di header membuat vault ditolak.

use super::VaultError;

pub const VERSION: u16 = 1;
pub const SALT_LEN: usize = 16;
pub const NONCE_LEN: usize = 24;
pub const HEADER_LEN: usize = AT_NONCE + NONCE_LEN;

const MAGIC: &[u8; 8] = b"CMVAULT\0";
const TAG_LEN: usize = 16;

// Posisi tiap bidang di header; masing-masing berurutan setelah bidang sebelumnya.
const AT_VERSION: usize = MAGIC.len();
const AT_MEMORY: usize = AT_VERSION + 2;
const AT_ITERATIONS: usize = AT_MEMORY + 4;
const AT_PARALLELISM: usize = AT_ITERATIONS + 4;
const AT_SALT: usize = AT_PARALLELISM + 4;
const AT_NONCE: usize = AT_SALT + SALT_LEN;

// Batas atas melindungi dari file yang sengaja dibuat agar program menghabiskan memori/waktu.
const MAX_MEMORY_KIB: u32 = 262_144; // 256 MiB
const MAX_ITERATIONS: u32 = 100;
const MAX_PARALLELISM: u32 = 8;

/// Parameter Argon2id. Disimpan di header supaya vault tetap bisa dibuka
/// walau parameter bawaan program berubah.
#[derive(Clone, Copy, Debug)]
pub struct KdfParams {
    pub memory_kib: u32,
    pub iterations: u32,
    pub parallelism: u32,
}

impl KdfParams {
    pub fn validate(&self) -> Result<(), VaultError> {
        let ok = (1..=MAX_ITERATIONS).contains(&self.iterations)
            && (1..=MAX_PARALLELISM).contains(&self.parallelism)
            && (8 * self.parallelism..=MAX_MEMORY_KIB).contains(&self.memory_kib);
        if ok {
            Ok(())
        } else {
            Err(VaultError::InvalidFormat(
                "parameter Argon2id di luar batas",
            ))
        }
    }
}

pub struct Header {
    pub params: KdfParams,
    pub salt: [u8; SALT_LEN],
    pub nonce: [u8; NONCE_LEN],
}

impl Header {
    pub fn to_bytes(&self) -> [u8; HEADER_LEN] {
        let mut out = [0u8; HEADER_LEN];
        out[..MAGIC.len()].copy_from_slice(MAGIC);
        out[AT_VERSION..AT_MEMORY].copy_from_slice(&VERSION.to_le_bytes());
        out[AT_MEMORY..AT_ITERATIONS].copy_from_slice(&self.params.memory_kib.to_le_bytes());
        out[AT_ITERATIONS..AT_PARALLELISM].copy_from_slice(&self.params.iterations.to_le_bytes());
        out[AT_PARALLELISM..AT_SALT].copy_from_slice(&self.params.parallelism.to_le_bytes());
        out[AT_SALT..AT_NONCE].copy_from_slice(&self.salt);
        out[AT_NONCE..].copy_from_slice(&self.nonce);
        out
    }

    /// Membaca dan memeriksa header dari seluruh isi file.
    pub fn parse(file: &[u8]) -> Result<Header, VaultError> {
        if !file.starts_with(MAGIC) {
            return Err(VaultError::InvalidFormat("bukan file vault cm"));
        }
        if file.len() < HEADER_LEN + TAG_LEN {
            return Err(VaultError::InvalidFormat("file vault terpotong"));
        }
        let version = u16::from_le_bytes([file[AT_VERSION], file[AT_VERSION + 1]]);
        if version != VERSION {
            return Err(VaultError::UnsupportedVersion(version));
        }
        let params = KdfParams {
            memory_kib: u32_at(file, AT_MEMORY),
            iterations: u32_at(file, AT_ITERATIONS),
            parallelism: u32_at(file, AT_PARALLELISM),
        };
        params.validate()?;
        let mut salt = [0u8; SALT_LEN];
        salt.copy_from_slice(&file[AT_SALT..AT_NONCE]);
        let mut nonce = [0u8; NONCE_LEN];
        nonce.copy_from_slice(&file[AT_NONCE..HEADER_LEN]);
        Ok(Header {
            params,
            salt,
            nonce,
        })
    }
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

#[cfg(test)]
mod tests;
