// A fake clipboard for tests (only compiled by `cargo test`).

use super::Board;
use std::cell::RefCell;
use std::rc::Rc;

/// Its content can be inspected and changed from a test, for example to imitate the user
/// copying something else.
#[derive(Clone, Default)]
pub struct Fake(pub Rc<RefCell<Option<String>>>);

impl Board for Fake {
    fn set(&mut self, text: &str) -> Result<(), String> {
        *self.0.borrow_mut() = Some(text.to_string());
        Ok(())
    }
    fn get(&mut self) -> Result<String, String> {
        self.0.borrow().clone().ok_or_else(|| "empty".to_string())
    }
    fn clear(&mut self) -> Result<(), String> {
        *self.0.borrow_mut() = None;
        Ok(())
    }
}
