// A master password field. The text lives in one buffer that is large enough never to move in
// memory and is overwritten with zeros when dropped, and egui's undo history (which would keep
// copies) is emptied after every frame. egui itself does not allow copying from a password
// field. What egui and Windows hold of the typed keys is not under our control.

use eframe::egui;
use zeroize::{Zeroize, Zeroizing};

const MAX_CHARS: usize = 256;
/// A character takes at most four bytes, so the buffer never has to grow.
const BUFFER_BYTES: usize = MAX_CHARS * 4;
const FIELD_WIDTH: f32 = 320.0;

pub struct SecretInput {
    text: Zeroizing<String>,
    /// Ask for the keyboard focus the next time the field is shown.
    pub focus: bool,
}

impl Default for SecretInput {
    fn default() -> Self {
        Self {
            text: Zeroizing::new(String::with_capacity(BUFFER_BYTES)),
            focus: false,
        }
    }
}

impl SecretInput {
    pub fn focused() -> Self {
        Self {
            focus: true,
            ..Self::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Hands the text over (to a worker thread) and leaves a fresh, empty field.
    pub fn take(&mut self) -> Zeroizing<String> {
        std::mem::replace(&mut self.text, Self::default().text)
    }

    pub fn clear(&mut self) {
        self.text.zeroize();
    }

    /// The labelled field. Returns `true` when Enter was pressed in it.
    pub fn show(&mut self, ui: &mut egui::Ui, label: &str) -> bool {
        let label = ui.label(label);
        let mut output = egui::TextEdit::singleline(&mut *self.text)
            .password(true)
            .char_limit(MAX_CHARS)
            .desired_width(FIELD_WIDTH)
            .show(ui);
        output.state.clear_undoer();
        let response = output.response.response.labelled_by(label.id);
        output.state.store(ui.ctx(), response.id);
        if std::mem::take(&mut self.focus) {
            response.request_focus();
        }
        response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
    }
}
