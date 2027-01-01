// A secret field: a master password, or a secret of an entry. The text lives in one buffer that is large enough never to move in
// memory and is overwritten with zeros when dropped, and egui's undo history (which would keep
// copies) is emptied after every frame. A field cannot be copied from, hidden or shown. What egui and Windows hold of the typed keys is not under our control.

use eframe::egui;
use zeroize::{Zeroize, Zeroizing};

const MAX_CHARS: usize = 256;
/// For an entry's secret, so that a secret key pasted in groups is not cut off before the
/// separators are removed. The vault checks the real limits.
const LONG_CHARS: usize = 1024;
const FIELD_WIDTH: f32 = 320.0;

pub struct SecretInput {
    text: Zeroizing<String>,
    limit: usize,
    /// Ask for the keyboard focus the next time the field is shown.
    pub focus: bool,
}

impl Default for SecretInput {
    fn default() -> Self {
        Self::with_limit(MAX_CHARS)
    }
}

impl SecretInput {
    pub fn focused() -> Self {
        Self {
            focus: true,
            ..Self::default()
        }
    }

    pub fn long() -> Self {
        Self::with_limit(LONG_CHARS)
    }

    fn with_limit(limit: usize) -> Self {
        Self {
            // A character takes at most four bytes, so the buffer never has to grow.
            text: Zeroizing::new(String::with_capacity(limit * 4)),
            limit,
            focus: false,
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
        std::mem::replace(&mut self.text, Self::with_limit(self.limit).text)
    }

    /// Puts a generated value in the field, in the same buffer.
    pub fn set(&mut self, value: &str) {
        self.text.zeroize();
        self.text.extend(value.chars().take(self.limit));
    }

    pub fn clear(&mut self) {
        self.text.zeroize();
    }

    /// The labelled field. Returns `true` when Enter was pressed in it.
    pub fn show(&mut self, ui: &mut egui::Ui, label: &str) -> bool {
        self.show_as(ui, label, false)
    }

    /// Like `show`, in the clear when `reveal` is set.
    pub fn show_as(&mut self, ui: &mut egui::Ui, label: &str, reveal: bool) -> bool {
        let label = ui.label(label);
        // From the label, which egui numbers, so two fields never share an id.
        let id = label.id.with("secret");
        // A shown secret must not reach the clipboard this way: only the copy button of the
        // entry's window clears what it copied.
        if reveal && ui.memory(|memory| memory.has_focus(id)) {
            ui.input_mut(|input| {
                input
                    .events
                    .retain(|event| !matches!(event, egui::Event::Copy | egui::Event::Cut));
            });
        }
        let mut output = egui::TextEdit::singleline(&mut *self.text)
            .id(id)
            .font(egui::TextStyle::Monospace)
            .password(!reveal)
            .char_limit(self.limit)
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

#[cfg(test)]
mod tests;
