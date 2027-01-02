// Adding and editing one entry (CP33), in a floating window over the list. The form only holds
// what was typed; `view` saves it through `app::Session`. Closing with unsaved input asks first.

use super::browse::letter;
use super::generate_panel::GeneratePanel;
use super::icons::{self, Glyph};
use super::picker::{self, Picked};
use super::screens::{ask, icon_button, just_opened, message_line, modal, primary, Question};
use super::secret::SecretInput;
use super::theme::Palette;
use super::view::Message;
use crate::app::{EntryEdit, NewEntry, Secret, SecretEdit};
use crate::vault::Entry;
use eframe::egui::{self, vec2, Align, Layout, Sense};
use zeroize::{Zeroize, Zeroizing};

const WIDTH: f32 = 440.0;
const SCROLL_BAR: f32 = 12.0;
const KINDS: [Secret; 3] = [Secret::Password, Secret::Pin, Secret::Key];

pub enum FormAction {
    Save,
    /// Close without saving; the user has confirmed if anything would be lost.
    Close,
}

/// The fields that are not secret.
#[derive(Clone, Default, PartialEq)]
pub struct Fields {
    pub name: String,
    pub service: String,
    pub icon: String,
    pub email: String,
    pub username: String,
    pub url: String,
    pub notes: String,
}

pub struct EntryForm {
    /// The name of the entry being edited; `None` for a new one.
    pub editing: Option<String>,
    pub fields: Fields,
    initial: Fields,
    /// Which of the three secrets the field shows. What was typed for the others is kept.
    pub kind: Secret,
    /// In the order of `KINDS`.
    secrets: [SecretInput; 3],
    stored: [bool; 3],
    remove: [bool; 3],
    /// The secret field is shown in the clear.
    reveal: bool,
    /// The generator's options; new for every form, so it starts from the defaults.
    generator: GeneratePanel,
    /// The search text of the icon picker while it is open.
    picker: Option<String>,
    /// Asking whether to discard the input.
    asking: bool,
    /// Ask for the keyboard focus the next time the form is shown.
    focus: bool,
}

impl Fields {
    /// Not secrets by name, but notes and account names are private too.
    fn wipe(&mut self) {
        for text in [
            &mut self.name,
            &mut self.service,
            &mut self.email,
            &mut self.username,
            &mut self.url,
            &mut self.notes,
        ] {
            text.zeroize();
        }
    }
}

impl Drop for EntryForm {
    fn drop(&mut self) {
        self.fields.wipe();
        self.initial.wipe();
    }
}

fn index(kind: Secret) -> usize {
    match kind {
        Secret::Password => 0,
        Secret::Pin => 1,
        Secret::Key => 2,
    }
}

fn noun(kind: Secret) -> &'static str {
    match kind {
        Secret::Password => "password",
        Secret::Pin => "PIN",
        Secret::Key => "secret key",
    }
}

fn title(kind: Secret) -> &'static str {
    match kind {
        Secret::Password => "Password",
        Secret::Pin => "PIN",
        Secret::Key => "Secret key",
    }
}

impl EntryForm {
    pub fn add() -> Self {
        Self::with(None, Fields::default(), [false; 3])
    }

    /// A new entry with a password already generated and the options open.
    pub fn add_with_generator() -> Self {
        let mut form = Self::add();
        let kind = form.kind;
        form.generator.open(kind, &mut form.secrets[index(kind)]);
        form
    }

    pub fn edit(entry: &Entry) -> Self {
        let fields = Fields {
            name: entry.name.clone(),
            service: entry.service.clone(),
            icon: entry.icon.clone(),
            email: entry.email.clone(),
            username: entry.username.clone(),
            url: entry.url.clone(),
            notes: entry.notes.clone(),
        };
        let stored = [&entry.password, &entry.pin, &entry.secret_key].map(|s| !s.is_empty());
        Self::with(Some(entry.name.clone()), fields, stored)
    }

    fn with(editing: Option<String>, fields: Fields, stored: [bool; 3]) -> Self {
        // An entry opens on the first secret it has.
        let kind = KINDS
            .into_iter()
            .find(|&kind| stored[index(kind)])
            .unwrap_or_default();
        Self {
            editing,
            initial: fields.clone(),
            fields,
            kind,
            secrets: std::array::from_fn(|_| SecretInput::long()),
            stored,
            remove: [false; 3],
            reveal: false,
            generator: GeneratePanel::default(),
            picker: None,
            asking: false,
            focus: true,
        }
    }

    /// Whether closing would lose something.
    pub fn changed(&self) -> bool {
        self.fields != self.initial
            || self.remove.contains(&true)
            || self.secrets.iter().any(|secret| !secret.is_empty())
    }

    #[cfg(test)]
    pub fn secret_mut(&mut self, kind: Secret) -> &mut SecretInput {
        &mut self.secrets[index(kind)]
    }

    /// A copy of what was typed; the form keeps its own until the entry is saved.
    fn typed(&self, kind: Secret) -> Zeroizing<String> {
        Zeroizing::new(self.secrets[index(kind)].as_str().to_owned())
    }

    pub fn new_entry(&self) -> NewEntry {
        let fields = self.fields.clone();
        NewEntry {
            name: fields.name,
            service: fields.service,
            username: fields.username,
            email: fields.email,
            url: fields.url,
            notes: fields.notes,
            password: self.typed(Secret::Password),
            pin: self.typed(Secret::Pin),
            secret_key: self.typed(Secret::Key),
            icon: fields.icon,
        }
    }

    /// Only what differs from the stored entry, so an untouched field is never rewritten.
    pub fn edits(&self) -> EntryEdit {
        let changed = |now: &String, before: &String| (now != before).then(|| now.clone());
        let secret = |kind| SecretEdit {
            value: self.typed(kind),
            clear: self.remove[index(kind)],
        };
        let (now, before) = (&self.fields, &self.initial);
        EntryEdit {
            rename: changed(&now.name, &before.name),
            service: changed(&now.service, &before.service),
            username: changed(&now.username, &before.username),
            email: changed(&now.email, &before.email),
            url: changed(&now.url, &before.url),
            notes: changed(&now.notes, &before.notes),
            password: secret(Secret::Password),
            pin: secret(Secret::Pin),
            secret_key: secret(Secret::Key),
            icon: changed(&now.icon, &before.icon),
        }
    }

    /// Esc, a click outside, or a close button: one step back.
    pub fn back(&mut self) -> Option<FormAction> {
        if self.picker.take().is_some() || std::mem::take(&mut self.asking) {
            return None;
        }
        if self.changed() {
            self.asking = true;
            return None;
        }
        Some(FormAction::Close)
    }

    /// Draws the window over everything else.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        colors: &Palette,
        message: Option<&Message>,
    ) -> Option<FormAction> {
        let screen = ctx.content_rect().size();
        let fresh = just_opened(ctx, "entry-form");
        let window = modal(ctx, "entry-form").show(ctx, |ui| {
            ui.set_width(WIDTH.min(screen.x - 80.0));
            if self.picker.is_some() {
                self.pick(ui, colors, screen.y - 228.0);
                None
            } else {
                self.entry(ui, colors, message, screen.y - 228.0, fresh)
            }
        });
        let closed = window.should_close();
        let mut action = window.inner;
        if closed && !self.asking {
            action = self.back();
        }
        if !self.asking {
            return action;
        }
        let question = Question {
            id: "confirm-discard",
            text: "Discard what you typed?",
            yes: "Discard",
            no: "Keep editing",
            dangerous: false,
        };
        let discard = ask(ctx, colors, &question)?;
        self.asking = false;
        discard.then_some(FormAction::Close)
    }

    fn pick(&mut self, ui: &mut egui::Ui, colors: &Palette, height: f32) {
        let Some(query) = &mut self.picker else {
            return;
        };
        let focus = std::mem::take(&mut self.focus);
        match picker::show(ui, colors, query, &self.fields.icon, focus, height) {
            Some(Picked::Icon(name)) => {
                self.fields.icon = name;
                self.picker = None;
            }
            Some(Picked::Back) => self.picker = None,
            None => {}
        }
    }

    fn entry(
        &mut self,
        ui: &mut egui::Ui,
        colors: &Palette,
        message: Option<&Message>,
        height: f32,
        fresh: bool,
    ) -> Option<FormAction> {
        let mut action = None;
        ui.horizontal(|ui| {
            ui.heading(if self.editing.is_some() {
                "Edit entry"
            } else {
                "Add entry"
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_button(ui, colors, Glyph::Close, "Close (Esc)").clicked() {
                    action = self.back();
                }
            });
        });
        ui.separator();
        let mut scroll = egui::ScrollArea::vertical()
            .max_height(height)
            .min_scrolled_height(height);
        if fresh {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        let entered = scroll.show(ui, |ui| self.inputs(ui, colors)).inner;
        // Outside the scrolling part, so that an error and the buttons are always in view.
        ui.separator();
        if let Some(message) = message {
            message_line(ui, colors, message);
        }
        ui.horizontal(|ui| {
            if primary(ui, colors, "Save") || entered {
                action = Some(FormAction::Save);
            }
            if ui.button("Cancel").clicked() {
                action = self.back();
            }
        });
        action
    }

    /// The fields. Returns `true` when Enter was pressed in a one-line field.
    fn inputs(&mut self, ui: &mut egui::Ui, colors: &Palette) -> bool {
        // Room for the scroll bar, so that it does not cover the fields.
        ui.set_width(ui.available_width() - SCROLL_BAR);
        let focus = std::mem::take(&mut self.focus);
        let mut entered = line(ui, "Name", &mut self.fields.name, focus);
        entered |= line(
            ui,
            "Service (optional, groups entries)",
            &mut self.fields.service,
            false,
        );
        self.icon_row(ui, colors);
        entered |= line(ui, "Email", &mut self.fields.email, false);
        entered |= line(ui, "Username", &mut self.fields.username, false);
        entered |= self.secret(ui, colors);
        entered |= line(ui, "URL", &mut self.fields.url, false);
        let label = ui.label("Notes (do not put secrets here)");
        ui.add(
            egui::TextEdit::multiline(&mut self.fields.notes)
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        )
        .labelled_by(label.id);
        entered
    }

    fn icon_row(&mut self, ui: &mut egui::Ui, colors: &Palette) {
        let fields = &self.fields;
        let found = icons::resolve(&fields.icon, &fields.service, &fields.url);
        ui.label("Icon");
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
            match found {
                Some(icon) => icons::service(ui, rect.shrink(4.0), icon, colors.accent),
                None => {
                    let of = if fields.service.is_empty() {
                        &fields.name
                    } else {
                        &fields.service
                    };
                    letter(ui, rect, of, colors.accent);
                }
            }
            let automatic = fields.icon.is_empty();
            if ui.button("Choose icon").clicked() {
                self.picker = Some(String::new());
                self.focus = true;
            }
            ui.weak(match (automatic, found) {
                (false, _) => "chosen by hand",
                (true, Some(_)) => "automatic",
                (true, None) => "automatic: a letter",
            });
        });
    }

    fn secret(&mut self, ui: &mut egui::Ui, colors: &Palette) -> bool {
        ui.label("Type");
        ui.horizontal(|ui| {
            for kind in KINDS {
                if ui
                    .selectable_value(&mut self.kind, kind, title(kind))
                    .clicked()
                {
                    self.reveal = false;
                    self.generator.reset();
                }
            }
        });
        let kind = self.kind;
        let at = index(kind);
        let mut entered = false;
        // Each kind has its own widget, so cursor and history never carry over between them.
        ui.push_id(at, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    entered = self.secrets[at].show_as(ui, title(kind), self.reveal);
                });
                let (eye, verb) = if self.reveal {
                    (Glyph::EyeOff, "Hide")
                } else {
                    (Glyph::Eye, "Show")
                };
                ui.vertical(|ui| {
                    // Level with the field, under the line its label takes.
                    ui.add_space(ui.text_style_height(&egui::TextStyle::Body) + 8.0);
                    let label = format!("{verb} {}", noun(kind));
                    if icon_button(ui, colors, eye, &label).clicked() {
                        self.reveal = !self.reveal;
                    }
                });
                // A secret key is given by the other side, never generated.
                if kind != Secret::Key {
                    ui.vertical(|ui| {
                        ui.add_space(ui.text_style_height(&egui::TextStyle::Body) + 8.0);
                        let label = format!("Generate a {}", noun(kind));
                        if icon_button(ui, colors, Glyph::Generate, &label).clicked() {
                            self.generator.generate(kind, &mut self.secrets[at]);
                        }
                    });
                }
            });
        });
        // The options only set how the next value is made; the button above makes it.
        if kind != Secret::Key && ui.button("Options").clicked() {
            self.generator.toggle();
        }
        self.generator.show(ui, colors, kind);
        if self.stored[at] {
            ui.weak(format!("Leave empty to keep the stored {}.", noun(kind)));
            ui.checkbox(&mut self.remove[at], format!("Remove the {}", noun(kind)));
        }
        if kind == Secret::Key {
            ui.weak("Spaces, line breaks, and hyphens are removed when saving.");
        }
        for other in KINDS {
            if other != kind && !self.secrets[index(other)].is_empty() {
                ui.weak(format!("The {} you typed is saved too.", noun(other)));
            }
        }
        entered
    }
}

/// A labelled one-line field. Returns `true` when Enter was pressed in it.
fn line(ui: &mut egui::Ui, label: &str, value: &mut String, focus: bool) -> bool {
    let label = ui.label(label);
    let response = ui
        .add(egui::TextEdit::singleline(value).desired_width(f32::INFINITY))
        .labelled_by(label.id);
    if focus {
        response.request_focus();
    }
    response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
}

#[cfg(test)]
mod tests;
