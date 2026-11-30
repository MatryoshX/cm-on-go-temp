// Clipboard palsu untuk tes (hanya ikut dikompilasi oleh `cargo test`).

use super::Board;
use std::cell::RefCell;
use std::rc::Rc;

/// Isinya bisa dilihat dan diubah dari tes, misalnya untuk meniru pengguna menyalin hal lain.
#[derive(Clone, Default)]
pub struct Fake(pub Rc<RefCell<Option<String>>>);

impl Board for Fake {
    fn set(&mut self, text: &str) -> Result<(), String> {
        *self.0.borrow_mut() = Some(text.to_string());
        Ok(())
    }
    fn get(&mut self) -> Result<String, String> {
        self.0.borrow().clone().ok_or_else(|| "kosong".to_string())
    }
    fn clear(&mut self) -> Result<(), String> {
        *self.0.borrow_mut() = None;
        Ok(())
    }
}
