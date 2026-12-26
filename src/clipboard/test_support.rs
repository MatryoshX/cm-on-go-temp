// A fake clipboard for tests (only compiled by `cargo test`).

use super::Board;
use std::sync::{Arc, Mutex};

/// Its content can be inspected and changed from a test, for example to imitate the user
/// copying something else.
#[derive(Clone, Default)]
pub struct Fake(pub Arc<Mutex<Option<String>>>);

impl Board for Fake {
    fn set(&mut self, text: &str) -> Result<(), String> {
        *self.0.lock().unwrap() = Some(text.to_string());
        Ok(())
    }
    fn get(&mut self) -> Result<String, String> {
        self.0
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| "empty".to_string())
    }
    fn clear(&mut self) -> Result<(), String> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}
