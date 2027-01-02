// The generator inside the add and edit form (CP34). The button next to the secret field fills it;
// "Options" shows how, and changing an option leaves the field alone (CP43). A new form starts
// from the defaults.

use super::icons::Glyph;
use super::screens::{icon_button, message_line};
use super::secret::SecretInput;
use super::spin;
use super::theme::Palette;
use super::view::Message;
use crate::app::{self, Generated, Secret};
use crate::generator::{self, Config, MAX_LENGTH, PIN_LENGTHS};
use eframe::egui;

const PIN_LENGTH: usize = 6;
const MIN_LENGTH: usize = 4;
const COLUMN: f32 = 160.0;

pub struct GeneratePanel {
    open: bool,
    /// Scroll the options into view the next time they are drawn.
    scroll: bool,
    config: Config,
    pin_length: usize,
    /// The strength of the last value, or why there is none.
    result: Option<Result<String, String>>,
}

impl Default for GeneratePanel {
    fn default() -> Self {
        Self {
            open: false,
            scroll: false,
            config: Config::default(),
            pin_length: PIN_LENGTH,
            result: None,
        }
    }
}

impl GeneratePanel {
    /// Fills `field` with a new value and shows the options.
    pub fn open(&mut self, kind: Secret, field: &mut SecretInput) {
        self.open = true;
        self.scroll = true;
        self.generate(kind, field);
    }

    /// Shows or hides the options.
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.scroll = self.open;
    }

    /// Closes and forgets the last result, which belongs to another field.
    pub fn reset(&mut self) {
        self.open = false;
        self.result = None;
    }

    /// A refused combination leaves the field as it was and says why.
    pub fn generate(&mut self, kind: Secret, field: &mut SecretInput) {
        let generated: Result<Generated, _> = match kind {
            Secret::Password => app::generate_password(&self.config),
            Secret::Pin => app::generate_pin(self.pin_length),
            Secret::Key => return,
        };
        self.result = Some(match generated {
            Ok(generated) => {
                field.set(&generated.value);
                Ok(format!(
                    "Strength: about {:.0} bits ({})",
                    generated.bits, generated.label
                ))
            }
            Err(e) => Err(e.message),
        });
    }

    /// The options, and under them what the last value was like. A refusal is also shown while
    /// the options are closed.
    pub fn show(&mut self, ui: &mut egui::Ui, colors: &Palette, kind: Secret) {
        if !self.open {
            if let Some(Err(why)) = &self.result {
                message_line(ui, colors, &Message::error(why.clone()));
            }
            return;
        }
        let frame = egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut changed = false;
            ui.horizontal(|ui| {
                ui.strong("Generator");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icon_button(ui, colors, Glyph::Close, "Close the generator").clicked() {
                        self.open = false;
                    }
                });
            });
            if kind == Secret::Pin {
                changed |= spin::show(ui, colors, "Length", &mut self.pin_length, PIN_LENGTHS);
            } else {
                changed |= self.password_options(ui, colors);
            }
            // The last result was made with other options.
            if changed {
                self.result = None;
            }
            match &self.result {
                Some(Ok(strength)) => {
                    ui.weak(strength);
                }
                Some(Err(why)) => message_line(ui, colors, &Message::error(why.clone())),
                None => {}
            }
        });
        if std::mem::take(&mut self.scroll) {
            frame.response.scroll_to_me(None);
        }
    }

    fn password_options(&mut self, ui: &mut egui::Ui, colors: &Palette) -> bool {
        let config = &mut self.config;
        let lengths = MIN_LENGTH..=MAX_LENGTH;
        let mut changed = spin::show(ui, colors, "Length", &mut config.length, lengths);
        ui.label("Include");
        // Two columns of fixed width, so that no label moves when something is ticked.
        egui::Grid::new("include")
            .min_col_width(COLUMN)
            .show(ui, |ui| {
                for (left, left_label, right, right_label) in [
                    (&mut config.lower, "a-z", &mut config.hiragana, "Hiragana"),
                    (&mut config.upper, "A-Z", &mut config.katakana, "Katakana"),
                    (&mut config.digits, "0-9", &mut config.kanji, "Kanji"),
                ] {
                    changed |= ui.checkbox(left, left_label).changed();
                    changed |= ui.checkbox(right, right_label).changed();
                    ui.end_row();
                }
                changed |= ui.checkbox(&mut config.symbols, "!@#").changed();
                ui.end_row();
            });
        if let Some(range) = generator::kanji_range(config) {
            // Follows the even share until it is chosen by hand, and stays within reach.
            let mut count = config
                .kanji_count
                .unwrap_or_else(|| generator::default_kanji_count(config))
                .clamp(*range.start(), *range.end());
            if spin::show(ui, colors, "Kanji characters", &mut count, range) {
                config.kanji_count = Some(count);
                changed = true;
            } else if config.kanji_count.is_some() {
                config.kanji_count = Some(count);
            }
        } else {
            config.kanji_count = None;
        }
        changed
    }
}

#[cfg(test)]
mod tests;
