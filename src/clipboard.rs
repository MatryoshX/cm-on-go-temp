// Clipboard sistem dengan pembersihan otomatis.
//
// Setelah password disalin, `Clipboard` mengingat salinannya dan waktu bersihnya. Saat waktunya
// tiba, clipboard HANYA dikosongkan bila isinya masih sama dengan yang kita salin; kalau
// pengguna sudah menyalin hal lain, isi itu tidak disentuh. Pemanggil yang menunggu waktunya
// (CLI memakai `sleep`, server web memakai batas waktu `recv_timeout`); tidak ada thread.
//
// Di Windows, salinan ditandai agar tidak masuk riwayat clipboard (Win+V) dan tidak diunggah ke
// clipboard cloud. Itu permintaan kepada Windows, bukan jaminan: program lain yang sudah
// membaca clipboard tetap menyimpan salinannya.

use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// Operasi clipboard yang dibutuhkan. Dipisah dari `Clipboard` supaya logika pembersihan bisa
/// dites dengan clipboard palsu (clipboard sungguhan tidak ada di lingkungan tes).
pub trait Board {
    fn set(&mut self, text: &str) -> Result<(), String>;
    fn get(&mut self) -> Result<String, String>;
    fn clear(&mut self) -> Result<(), String>;
}

struct SystemBoard;

impl SystemBoard {
    fn open() -> Result<arboard::Clipboard, String> {
        arboard::Clipboard::new().map_err(|e| format!("clipboard tidak bisa dibuka: {e}"))
    }
}

impl Board for SystemBoard {
    fn set(&mut self, text: &str) -> Result<(), String> {
        let mut board = Self::open()?;
        let request = board.set();
        #[cfg(windows)]
        let request = {
            use arboard::SetExtWindows;
            request.exclude_from_history().exclude_from_cloud()
        };
        request
            .text(text)
            .map_err(|e| format!("gagal menyalin ke clipboard: {e}"))
    }

    fn get(&mut self) -> Result<String, String> {
        Self::open()?
            .get_text()
            .map_err(|e| format!("gagal membaca clipboard: {e}"))
    }

    fn clear(&mut self) -> Result<(), String> {
        Self::open()?
            .clear()
            .map_err(|e| format!("gagal mengosongkan clipboard: {e}"))
    }
}

/// Salinan yang menunggu dibersihkan.
struct Pending {
    text: Zeroizing<String>,
    due: Instant,
}

pub struct Clipboard {
    board: Box<dyn Board>,
    clear_after: Duration,
    pending: Option<Pending>,
}

impl Clipboard {
    pub fn system(clear_after: Duration) -> Self {
        Self::with_board(Box::new(SystemBoard), clear_after)
    }

    pub fn with_board(board: Box<dyn Board>, clear_after: Duration) -> Self {
        Self {
            board,
            clear_after,
            pending: None,
        }
    }

    pub fn clear_after(&self) -> Duration {
        self.clear_after
    }

    /// Menyalin `text` dan menjadwalkan pembersihannya `clear_after` dari `now`.
    pub fn copy(&mut self, text: &str, now: Instant) -> Result<(), String> {
        self.board.set(text)?;
        self.pending = Some(Pending {
            text: Zeroizing::new(text.to_string()),
            due: now + self.clear_after,
        });
        Ok(())
    }

    /// Kapan salinan berikutnya harus dibersihkan (`None` bila tidak ada).
    pub fn due(&self) -> Option<Instant> {
        self.pending.as_ref().map(|p| p.due)
    }

    /// Membersihkan bila waktunya sudah tiba. Hasilnya seperti `clear_now`.
    pub fn clear_if_due(&mut self, now: Instant) -> Result<bool, String> {
        match self.due() {
            Some(due) if now >= due => self.clear_now(),
            _ => Ok(false),
        }
    }

    /// Mengosongkan clipboard sekarang bila isinya masih salinan kita. `Ok(true)` berarti
    /// dikosongkan; `Ok(false)` berarti tidak ada yang dikosongkan (tidak ada salinan, atau
    /// pengguna sudah menggantinya).
    pub fn clear_now(&mut self) -> Result<bool, String> {
        let Some(pending) = self.pending.take() else {
            return Ok(false);
        };
        let current = self.board.get().map(Zeroizing::new);
        if matches!(&current, Ok(text) if **text == *pending.text) {
            self.board.clear()?;
            return Ok(true);
        }
        Ok(false)
    }
}

#[cfg(test)]
pub(crate) mod test_support;
#[cfg(test)]
mod tests;
