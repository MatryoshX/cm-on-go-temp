// The icon picker of the entry form (CP33): every embedded service icon, filtered by name.

use super::icons::{self, Glyph};
use super::screens::icon_button;
use super::theme::Palette;
use eframe::egui::{self, vec2, Role, Sense, Stroke, StrokeKind, WidgetInfo};

const CELL: f32 = 36.0;

pub enum Picked {
    /// An icon by name, or an empty name for "choose automatically".
    Icon(String),
    Back,
}

/// Draws the picker in place of the form. `query` is the search text; `focus` puts the cursor
/// in it.
pub fn show(
    ui: &mut egui::Ui,
    colors: &Palette,
    query: &mut String,
    chosen: &str,
    focus: bool,
    height: f32,
) -> Option<Picked> {
    let mut picked = None;
    ui.horizontal(|ui| {
        if icon_button(ui, colors, Glyph::Left, "Back to the entry").clicked() {
            picked = Some(Picked::Back);
        }
        let label = ui.label("Search icons");
        let search = ui.text_edit_singleline(query).labelled_by(label.id);
        if focus {
            search.request_focus();
        }
    });
    if ui.button("Automatic").clicked() {
        picked = Some(Picked::Icon(String::new()));
    }
    let wanted = icons::slug(query);
    egui::ScrollArea::vertical()
        .max_height(height)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let mut found = false;
                for name in icons::names().filter(|name| name.contains(&wanted)) {
                    found = true;
                    if cell(ui, colors, name, name == chosen) {
                        picked = Some(Picked::Icon(name.to_owned()));
                    }
                }
                if !found {
                    ui.weak("No icon has this name.");
                }
            });
        });
    picked
}

/// One icon; true when clicked.
fn cell(ui: &mut egui::Ui, colors: &Palette, name: &'static str, current: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(CELL, CELL), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let border = if current || response.hovered() || response.has_focus() {
        colors.accent
    } else {
        colors.line
    };
    ui.painter()
        .rect_stroke(rect, 6.0, Stroke::new(1.0, border), StrokeKind::Inside);
    icons::service(ui, rect.shrink(8.0), name, colors.accent);
    response.on_hover_text(name).clicked()
}
