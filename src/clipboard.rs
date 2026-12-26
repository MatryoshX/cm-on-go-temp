// The system clipboard with automatic clearing.
//
// After a password is copied, `Clipboard` remembers the copy and when to clear it. When the time
// comes, the clipboard is cleared ONLY if it still holds what we copied; if the user has copied
// something else since, that content is left alone. The caller does the waiting (the CLI uses
// `sleep`, the web server uses the `recv_timeout` limit); there are no threads.
//
// On Windows the copy is marked so it stays out of the clipboard history (Win+V) and is not
// uploaded to the cloud clipboard. That is a request to Windows, not a guarantee: programs that
// have already read the clipboard keep their copy.

use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// The clipboard operations we need. Split from `Clipboard` so the clearing logic can be tested
/// with a fake clipboard (a real clipboard does not exist in the test environment).
pub trait Board: Send {
    fn set(&mut self, text: &str) -> Result<(), String>;
    fn get(&mut self) -> Result<String, String>;
    fn clear(&mut self) -> Result<(), String>;
}

struct SystemBoard;

impl SystemBoard {
    fn open() -> Result<arboard::Clipboard, String> {
        arboard::Clipboard::new().map_err(|e| format!("cannot open the clipboard: {e}"))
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
            .map_err(|e| format!("could not copy to the clipboard: {e}"))
    }

    fn get(&mut self) -> Result<String, String> {
        Self::open()?
            .get_text()
            .map_err(|e| format!("could not read the clipboard: {e}"))
    }

    fn clear(&mut self) -> Result<(), String> {
        Self::open()?
            .clear()
            .map_err(|e| format!("could not clear the clipboard: {e}"))
    }
}

/// A copy waiting to be cleared.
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

    /// Copies `text` and schedules clearing it `clear_after` from `now`.
    pub fn copy(&mut self, text: &str, now: Instant) -> Result<(), String> {
        self.board.set(text)?;
        self.pending = Some(Pending {
            text: Zeroizing::new(text.to_string()),
            due: now + self.clear_after,
        });
        Ok(())
    }

    /// When the next copy must be cleared (`None` if there is none).
    pub fn due(&self) -> Option<Instant> {
        self.pending.as_ref().map(|p| p.due)
    }

    /// Clears if the time has come. The result is the same as for `clear_now`.
    pub fn clear_if_due(&mut self, now: Instant) -> Result<bool, String> {
        match self.due() {
            Some(due) if now >= due => self.clear_now(),
            _ => Ok(false),
        }
    }

    /// Empties the clipboard now if it still holds our copy. `Ok(true)` means it was emptied;
    /// `Ok(false)` means nothing was emptied (there was no copy, or the user replaced it).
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
