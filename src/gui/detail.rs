// One entry in a floating window over the list (CP32): look at it, show, copy, or QR its
// secrets, edit it, or delete it. A secret is read from the vault only when asked for, and what shows
// it is dropped after a short time, when the window is closed, and when the vault locks.

use super::browse::letter;
use super::icons::{self, Glyph};
use super::screens::{icon_button, message_line, primary};
use super::theme::Palette;
use super::view::Message;
use crate::app::Secret;
use crate::clock;
use crate::vault::Entry;
use eframe::egui::{self, vec2, Align, Label, Layout, Rect, RichText, Sense};
use std::time::{Duration, Instant};
use zeroize::{Zeroize, Zeroizing};

/// How long a revealed secret and a QR code stay on screen.
const REVEAL_TIME: Duration = Duration::from_secs(15);
const QR_TIME: Duration = Duration::from_secs(30);
const WIDTH: f32 = 440.0;
const MASK: &str = "********";
/// A secret key is read in groups of this many characters; what is copied has no spaces.
const GROUP: usize = 4;
const QR_MODULE: f32 = 5.0;
/// The white margin a scanner needs around a QR code, in modules.
const QR_QUIET: usize = 4;

/// What is on screen in the clear. Only one thing at a time.
pub enum Shown {
    Value(Secret, Zeroizing<String>),
    /// The side length in modules, and one `1` (dark) or `0` per module, row by row.
    Qr(usize, Zeroizing<String>),
}

pub enum DetailAction {
    Close,
    Reveal(Secret),
    Copy(Secret),
    Qr,
    Edit,
    /// The user has confirmed.
    Delete,
}

/// The kinds of secret an entry has, in the order the window lists them. The first one is
/// what the list's copy button and the `c` shortcut copy.
pub fn secrets_of(entry: &Entry) -> impl Iterator<Item = Secret> + '_ {
    [
        (Secret::Password, &entry.password),
        (Secret::Pin, &entry.pin),
        (Secret::Key, &entry.secret_key),
    ]
    .into_iter()
    .filter(|(_, value)| !value.is_empty())
    .map(|(kind, _)| kind)
}

/// A secret's name inside a sentence.
pub fn noun(which: Secret) -> &'static str {
    match which {
        Secret::Password => "password",
        Secret::Pin => "PIN",
        Secret::Key => "secret key",
    }
}

pub struct Detail {
    pub name: String,
    icon: Option<&'static str>,
    /// Label and value, above and below the secrets.
    about: [(&'static str, String); 3],
    more: [(&'static str, String); 4],
    /// The kinds of secret the entry has.
    secrets: Vec<Secret>,
    shown: Option<(Shown, Instant)>,
    confirming: bool,
    /// Ask for the keyboard focus the next time the window is shown.
    focus: bool,
}

impl Drop for Detail {
    fn drop(&mut self) {
        for (_, text) in self.about.iter_mut().chain(&mut self.more) {
            text.zeroize();
        }
    }
}

impl Detail {
    pub fn new(entry: &Entry, icon: Option<&'static str>) -> Self {
        Self {
            name: entry.name.clone(),
            icon,
            about: [
                ("Service", entry.service.clone()),
                ("Username", entry.username.clone()),
                ("Email", entry.email.clone()),
            ],
            more: [
                ("URL", entry.url.clone()),
                ("Notes", entry.notes.clone()),
                ("Created", clock::format_utc(entry.created_at)),
                ("Updated", clock::format_utc(entry.updated_at)),
            ],
            secrets: secrets_of(entry).collect(),
            shown: None,
            confirming: false,
            focus: true,
        }
    }

    /// The secret the `c` shortcut copies: the first one the entry has. None while the window
    /// is asking a question.
    pub fn first_secret(&self) -> Option<Secret> {
        self.secrets.first().copied().filter(|_| !self.confirming)
    }

    pub fn show_secret(&mut self, shown: Shown, now: Instant) {
        let time = match shown {
            Shown::Value(..) => REVEAL_TIME,
            Shown::Qr(..) => QR_TIME,
        };
        self.shown = Some((shown, now + time));
    }

    pub fn hide(&mut self) {
        self.shown = None;
    }

    pub fn is_revealed(&self, which: Secret) -> bool {
        matches!(&self.shown, Some((Shown::Value(kind, _), _)) if *kind == which)
    }

    /// Hides what has been shown long enough. Returns when the next hiding is due.
    pub fn expire(&mut self, now: Instant) -> Option<Instant> {
        if self.shown.as_ref().is_some_and(|(_, until)| now >= *until) {
            self.hide();
        }
        self.shown.as_ref().map(|(_, until)| *until)
    }

    /// Draws the window over everything else.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        colors: &Palette,
        message: Option<&Message>,
    ) -> Option<DetailAction> {
        let screen = ctx.content_rect().size();
        let modal = egui::Modal::new(egui::Id::unique("entry-detail")).show(ctx, |ui| {
            ui.set_width(WIDTH.min(screen.x - 48.0));
            let mut action = self.head(ui, colors);
            if let Some(message) = message {
                message_line(ui, colors, message);
            }
            ui.separator();
            egui::ScrollArea::vertical()
                .max_height(screen.y - 160.0)
                .min_scrolled_height(screen.y - 160.0)
                .show(ui, |ui| {
                    let chosen = if self.confirming {
                        self.confirm(ui, colors)
                    } else {
                        self.body(ui, colors)
                    };
                    action = chosen.or(action.take());
                });
            action
        });
        // Esc or a click outside: first back out of the question, then close.
        if !modal.should_close() {
            return modal.inner;
        }
        if std::mem::take(&mut self.confirming) {
            None
        } else {
            Some(DetailAction::Close)
        }
    }

    fn head(&mut self, ui: &mut egui::Ui, colors: &Palette) -> Option<DetailAction> {
        let mut action = None;
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
            match self.icon {
                Some(icon) => icons::service(ui, rect.shrink(4.0), icon, colors.accent),
                None => letter(ui, rect, &self.name, colors.accent),
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let close = icon_button(ui, colors, Glyph::Close, "Close (Esc)");
                if std::mem::take(&mut self.focus) {
                    close.request_focus();
                }
                if close.clicked() {
                    action = Some(DetailAction::Close);
                }
                if icon_button(ui, colors, Glyph::Trash, "Delete entry").clicked() {
                    self.confirming = true;
                    self.hide();
                }
                if icon_button(ui, colors, Glyph::Edit, "Edit entry").clicked() {
                    action = Some(DetailAction::Edit);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(Label::new(RichText::new(&self.name).heading()).truncate());
                });
            });
        });
        action
    }

    fn confirm(&mut self, ui: &mut egui::Ui, colors: &Palette) -> Option<DetailAction> {
        ui.label(format!("Permanently delete the entry '{}'?", self.name));
        let mut action = None;
        ui.horizontal(|ui| {
            if primary(ui, colors, "Delete") {
                action = Some(DetailAction::Delete);
            }
            if ui.button("Cancel").clicked() {
                self.confirming = false;
            }
        });
        action
    }

    fn body(&self, ui: &mut egui::Ui, colors: &Palette) -> Option<DetailAction> {
        for (label, value) in &self.about {
            field(ui, label, value);
        }
        let mut action = None;
        for &which in &self.secrets {
            action = self.secret_row(ui, colors, which).or(action);
        }
        if let Some((Shown::Qr(width, cells), _)) = &self.shown {
            qr_code(ui, *width, cells);
            ui.weak("The QR code holds the password only and disappears by itself.");
        }
        for (label, value) in &self.more {
            field(ui, label, value);
        }
        action
    }

    fn secret_row(
        &self,
        ui: &mut egui::Ui,
        colors: &Palette,
        which: Secret,
    ) -> Option<DetailAction> {
        let title = match which {
            Secret::Password => "Password",
            Secret::Pin => "PIN",
            Secret::Key => "Secret key",
        };
        let noun = noun(which);
        let value = match &self.shown {
            Some((Shown::Value(kind, value), _)) if *kind == which => Some(value),
            _ => None,
        };
        let text = match value {
            Some(value) if which == Secret::Key => grouped(value),
            Some(value) => value.clone(),
            None => Zeroizing::new(MASK.to_owned()),
        };
        ui.weak(title);
        let mut action = None;
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if which == Secret::Password {
                    let label = "Show password as a QR code";
                    if icon_button(ui, colors, Glyph::Qr, label).clicked() {
                        action = Some(DetailAction::Qr);
                    }
                }
                if icon_button(ui, colors, Glyph::Copy, &format!("Copy {noun}")).clicked() {
                    action = Some(DetailAction::Copy(which));
                }
                let (eye, verb) = match value {
                    Some(_) => (Glyph::EyeOff, "Hide"),
                    None => (Glyph::Eye, "Show"),
                };
                if icon_button(ui, colors, eye, &format!("{verb} {noun}")).clicked() {
                    action = Some(DetailAction::Reveal(which));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    // Not selectable: copying goes through the button, which clears itself.
                    ui.add(
                        Label::new(RichText::new(text.as_str()).monospace())
                            .wrap()
                            .selectable(false),
                    );
                });
            });
        });
        action
    }
}

fn field(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.weak(label);
    let value = if value.is_empty() { "-" } else { value };
    ui.add(Label::new(value).wrap());
}

fn grouped(key: &str) -> Zeroizing<String> {
    let mut text = Zeroizing::new(String::with_capacity(key.len() * 2));
    for (index, character) in key.chars().enumerate() {
        if index > 0 && index % GROUP == 0 {
            text.push(' ');
        }
        text.push(character);
    }
    text
}

/// Black on white in both themes, so that a camera can read it.
fn qr_code(ui: &mut egui::Ui, width: usize, cells: &str) {
    let side = (width + 2 * QR_QUIET) as f32 * QR_MODULE;
    let (area, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    ui.painter().rect_filled(area, 0.0, egui::Color32::WHITE);
    let origin = area.min + vec2(1.0, 1.0) * (QR_QUIET as f32 * QR_MODULE);
    for (index, _) in cells.bytes().enumerate().filter(|(_, cell)| *cell == b'1') {
        let offset = vec2((index % width) as f32, (index / width) as f32) * QR_MODULE;
        let module = Rect::from_min_size(origin + offset, vec2(QR_MODULE, QR_MODULE));
        ui.painter().rect_filled(module, 0.0, egui::Color32::BLACK);
    }
}

#[cfg(test)]
mod tests;
