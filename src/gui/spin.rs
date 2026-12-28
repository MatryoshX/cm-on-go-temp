// A number box with two small arrows (CP34, ROADMAP-V5 decision 4). The number can be typed,
// stepped with the arrows (held down, they repeat), with the Up and Down keys, or with the mouse
// wheel while the box has the focus and the pointer is over it.

use super::icons::{self, Glyph};
use super::theme::Palette;
use eframe::egui::{self, Key, Modifiers, Role, Sense, WidgetInfo};
use std::ops::RangeInclusive;

const BOX_WIDTH: f32 = 72.0;
const ARROW: egui::Vec2 = egui::vec2(24.0, 16.0);
/// Seconds before a held arrow starts repeating, and between repeats.
const DELAY: f64 = 0.4;
const INTERVAL: f64 = 0.08;

/// The labelled box. Returns `true` when `value` changed.
pub fn show(
    ui: &mut egui::Ui,
    colors: &Palette,
    label: &str,
    value: &mut usize,
    range: RangeInclusive<usize>,
) -> bool {
    let before = *value;
    let name = ui.label(label);
    let id = name.id.with("spin");
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let focused = ui.memory(|memory| memory.has_focus(id));
        // While typing, the text may pass through values outside the range ("2" of "20").
        let mut text = ui
            .data(|data| data.get_temp::<String>(id))
            .filter(|_| focused)
            .unwrap_or_else(|| value.to_string());
        let mut steps = 0;
        if focused {
            steps += ui.input_mut(|input| {
                i32::from(input.consume_key(Modifiers::NONE, Key::ArrowUp))
                    - i32::from(input.consume_key(Modifiers::NONE, Key::ArrowDown))
            });
        }
        let response = ui
            .add(
                egui::TextEdit::singleline(&mut text)
                    .id(id)
                    .char_limit(3)
                    .desired_width(BOX_WIDTH),
            )
            .labelled_by(name.id);
        if response.changed() {
            if let Some(typed) = parse(&text, &range) {
                *value = typed;
            }
        }
        if focused && response.hovered() {
            steps += wheel(ui);
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            steps += i32::from(arrow(ui, colors, Glyph::Up, &format!("Increase {label}")));
            steps -= i32::from(arrow(ui, colors, Glyph::Down, &format!("Decrease {label}")));
        });
        if steps != 0 {
            *value = step(*value, steps, &range);
            text = value.to_string();
        }
        ui.data_mut(|data| data.insert_temp(id, text));
    });
    *value != before
}

fn parse(text: &str, range: &RangeInclusive<usize>) -> Option<usize> {
    text.trim().parse().ok().filter(|n| range.contains(n))
}

fn step(value: usize, steps: i32, range: &RangeInclusive<usize>) -> usize {
    value
        .saturating_add_signed(steps as isize)
        .clamp(*range.start(), *range.end())
}

/// One step per wheel movement, and the scrolling is kept from the form behind.
fn wheel(ui: &egui::Ui) -> i32 {
    ui.input_mut(|input| {
        input.smooth_scroll_delta = egui::Vec2::ZERO;
        input
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::MouseWheel { delta, .. } if delta.y != 0.0 => {
                    Some(if delta.y > 0.0 { 1 } else { -1 })
                }
                _ => None,
            })
            .sum()
    })
}

/// An arrow button. Returns `true` on press, and again and again while held.
fn arrow(ui: &mut egui::Ui, colors: &Palette, glyph: Glyph, label: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(ARROW, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    let color = if response.hovered() || response.has_focus() {
        colors.accent
    } else {
        colors.text
    };
    icons::glyph(
        ui,
        egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(14.0)),
        glyph,
        color,
    );
    // Enter or Space on the focused button; the pointer is handled below.
    if response.clicked() && !response.clicked_by(egui::PointerButton::Primary) {
        return true;
    }
    let next = response.id.with("repeat");
    if !response.is_pointer_button_down_on() {
        ui.data_mut(|data| data.remove::<f64>(next));
        return false;
    }
    ui.ctx().request_repaint();
    let now = ui.input(|input| input.time);
    ui.data_mut(|data| match data.get_temp::<f64>(next) {
        None => {
            data.insert_temp(next, now + DELAY);
            true
        }
        Some(due) if now >= due => {
            data.insert_temp(next, now + INTERVAL);
            true
        }
        Some(_) => false,
    })
}

#[cfg(test)]
mod tests;
