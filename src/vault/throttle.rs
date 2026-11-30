// Jeda bertahap setelah master password salah berulang.
//
// Dua kali salah pertama bebas (salah ketik wajar). Mulai kesalahan ketiga berturut-turut,
// percobaan berikutnya baru diterima setelah jeda 2, 4, 8, 16, 32, lalu 60 detik.
// Jumlah salah dan waktunya dicatat di `<vault>.fail` (hanya dua angka, bukan rahasia); berhasil
// membuka vault menghapus catatan itu.
//
// Catatan jujur: ini hanya mencegah salah ketik berulang dan tebak-tebakan langsung lewat
// program ini. Siapa pun yang punya salinan file vault tidak melewati program kita sama sekali
// dan bisa menebak offline; satu-satunya penghalangnya Argon2id dan master password yang kuat.
// File `.fail` pun bisa dihapus siapa saja yang bisa menulis di folder vault.

use super::storage::with_suffix;
use super::VaultError;
use crate::clock;
use std::fs;
use std::path::{Path, PathBuf};

const FREE_FAILURES: u64 = 2;
const MAX_DELAY_SECS: u64 = 60;

fn state_path(vault: &Path) -> PathBuf {
    with_suffix(vault, "fail")
}

/// Jeda (detik) yang berlaku setelah `failures` kali salah berturut-turut.
fn delay_secs(failures: u64) -> u64 {
    if failures <= FREE_FAILURES {
        return 0;
    }
    (1u64 << (failures - FREE_FAILURES).min(6)).min(MAX_DELAY_SECS)
}

/// Jumlah salah berturut-turut dan waktu (detik sejak 1970) salah terakhir. File yang hilang
/// atau rusak dianggap belum pernah salah.
fn read_state(path: &Path) -> (u64, u64) {
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut numbers = text.split_whitespace().map(|n| n.parse().unwrap_or(0));
    (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0))
}

/// Gagal dengan `TooManyAttempts` bila jeda masih berlaku. Dipanggil sebelum meminta password.
pub fn check_delay(vault: &Path) -> Result<(), VaultError> {
    check_delay_at(vault, clock::now_unix())
}

fn check_delay_at(vault: &Path, now: u64) -> Result<(), VaultError> {
    let (failures, last) = read_state(&state_path(vault));
    let until = last.saturating_add(delay_secs(failures));
    if now < until {
        // Dibatasi agar jam komputer yang mundur tidak mengunci vault berhari-hari.
        return Err(VaultError::TooManyAttempts(
            (until - now).min(MAX_DELAY_SECS),
        ));
    }
    Ok(())
}

pub fn record_failure(vault: &Path) {
    record_failure_at(vault, clock::now_unix());
}

fn record_failure_at(vault: &Path, now: u64) {
    let path = state_path(vault);
    let (failures, _) = read_state(&path);
    // Gagal menulis (misalnya flashdisk read-only) tidak boleh menghalangi pemakaian.
    let _ = fs::write(path, format!("{} {now}\n", failures.saturating_add(1)));
}

pub fn reset(vault: &Path) {
    // Catatan yang memang tidak ada bukan masalah.
    let _ = fs::remove_file(state_path(vault));
}

#[cfg(test)]
mod tests;
