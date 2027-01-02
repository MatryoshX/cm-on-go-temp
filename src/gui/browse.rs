// The open vault (CP31): a sidebar, the list of entries, and the window over it. Rows are a copy of the names, so
// drawing needs no access to the session; the list holds no secrets.

use super::detail::{self, Detail};
use super::form::EntryForm;
use super::icons::{self, Glyph};
use super::pages::{self, Dialog, Nav, Page, PageAction};
use super::screens::{icon_button, message_line, theme_glyph, Action};
use super::theme::Palette;
use super::view::Message;
use crate::app::Secret;
use crate::clock;
use crate::settings::Theme;
use crate::vault::Entry;
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Rect, Response,
    Role, Sense, Stroke, StrokeKind, UiBuilder, WidgetInfo,
};
use std::collections::BTreeSet;

const SIDEBAR_WIDTH: f32 = 220.0;
const RAIL_WIDTH: f32 = 56.0;
const LIST_WIDTH: f32 = 960.0;
const ROW_HEIGHT: f32 = 34.0;
const ICON: f32 = 20.0;
const BADGE: f32 = 28.0;
const COPY: f32 = 32.0;
const DATE_WIDTH: f32 = 104.0;
/// A narrower row puts the date under the name instead of beside it.
const NARROW_ROW: f32 = 360.0;
const NARROW_ROW_HEIGHT: f32 = 48.0;

pub struct Row {
    pub name: String,
    service: String,
    icon: Option<&'static str>,
    /// The date of the last change (UTC).
    updated: String,
    /// What the row's copy button copies.
    secret: Option<Secret>,
}

impl From<&Entry> for Row {
    fn from(entry: &Entry) -> Self {
        Self {
            name: entry.name.clone(),
            service: entry.service.clone(),
            icon: icons::resolve(&entry.icon, &entry.service, &entry.url),
            updated: clock::format_utc(entry.updated_at)
                .chars()
                .take(10)
                .collect(),
            secret: detail::secrets_of(entry).next(),
        }
    }
}

#[derive(Default)]
pub struct Browser {
    pub query: String,
    pub rows: Vec<Row>,
    /// The entry whose window is open.
    pub detail: Option<Box<Detail>>,
    /// The add or edit form; it is drawn instead of the detail window.
    pub form: Option<Box<EntryForm>>,
    /// The page beside the sidebar, and the window over it.
    pub page: Page,
    pub dialog: Option<Dialog>,
    /// Put the keyboard focus in the search field the next time it is shown.
    pub focus_search: bool,
    /// Services (lower case) whose group is closed.
    folded: BTreeSet<String>,
    /// The sidebar is shrunk to its icons.
    rail: bool,
}

/// The list sorts the entries of one service next to each other; an entry without a service is
/// a group of its own.
fn groups(rows: &[Row]) -> impl Iterator<Item = &[Row]> {
    rows.chunk_by(|a, b| {
        !a.service.is_empty() && a.service.to_lowercase() == b.service.to_lowercase()
    })
}

fn count_label(count: usize) -> String {
    match count {
        1 => "1 entry".to_owned(),
        _ => format!("{count} entries"),
    }
}

pub fn show(
    ui: &mut egui::Ui,
    colors: &Palette,
    browser: &mut Browser,
    theme: Theme,
    lock_on_minimize: bool,
    busy: bool,
    message: Option<&Message>,
) -> Option<Action> {
    // Not wrapped in a scope of its own: a panel inside one would leave no room for the page.
    let mut action = sidebar(ui, colors, browser, theme, lock_on_minimize, busy);
    // While a window is open the message belongs there, above the list.
    let below = message.filter(|_| browser.detail.is_none() && browser.form.is_none());
    egui::CentralPanel::default().show(ui, |ui| {
        if busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Working...");
            });
            ui.disable();
        }
        if !matches!(browser.page, Page::Entries) {
            let chosen = pages::show(ui, colors, &mut browser.page, below);
            action = chosen.map(Action::Page).or(action.take());
            return;
        }
        // Under the list, not over it: a message must not move the rows that were just clicked.
        if let Some(message) = below {
            egui::Panel::bottom("list-message")
                .frame(Frame::new().inner_margin(egui::Margin {
                    left: pages::INDENT as i8,
                    top: 6,
                    ..Default::default()
                }))
                .show_separator_line(false)
                .show(ui, |ui| message_line(ui, colors, message));
        }
        ui.horizontal_top(|ui| {
            ui.add_space(pages::INDENT);
            ui.vertical(|ui| {
                ui.set_width(LIST_WIDTH.min(ui.available_width()));
                ui.add_space(12.0);
                action = list(ui, colors, browser).or(action.take());
            });
        });
    });
    if let Some(form) = &mut browser.form {
        action = form
            .show(ui.ctx(), colors, message)
            .map(Action::Form)
            .or(action);
    } else if let Some(detail) = &mut browser.detail {
        action = detail
            .show(ui.ctx(), colors, message)
            .map(Action::Detail)
            .or(action);
    } else if let Some(dialog) = &browser.dialog {
        action = pages::dialog(ui.ctx(), colors, dialog)
            .map(Action::Page)
            .or(action);
    }
    action
}

/// A full-width clickable line that can be reached with the keyboard. Returns its response and
/// whether the pointer or the focus is on it.
fn strip(
    ui: &mut egui::Ui,
    colors: &Palette,
    label: &str,
    current: bool,
    height: f32,
) -> (Response, bool) {
    let size = vec2(ui.available_width(), height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    // Not `hovered`: the row stays lit while the pointer is on its copy button.
    let active = response.contains_pointer() || response.has_focus();
    if active || current {
        let strength = if current { 0.16 } else { 0.08 };
        ui.painter()
            .rect_filled(rect, 6.0, colors.accent.gamma_multiply(strength));
    }
    if response.has_focus() {
        let stroke = Stroke::new(1.0, colors.accent);
        ui.painter()
            .rect_stroke(rect, 6.0, stroke, StrokeKind::Inside);
    }
    (response, active)
}

/// One line of text, cut with "..." where it would pass `right`.
fn text(ui: &egui::Ui, left: f32, right: f32, middle: f32, content: &str, color: Color32) {
    let mut job = egui::text::LayoutJob::simple_singleline(
        content.to_owned(),
        FontId::proportional(15.0),
        color,
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width((right - left).max(0.0));
    let galley = ui.painter().layout_job(job);
    let top = middle - galley.size().y / 2.0;
    ui.painter().galley(pos2(left, top), galley, color);
}

/// The square area of `size` whose left edge is at `left`, centred on the line.
fn square(line: Rect, left: f32, size: f32) -> Rect {
    Rect::from_center_size(pos2(left + size / 2.0, line.center().y), vec2(size, size))
}

/// A sidebar button: an icon, and a label unless the sidebar is a rail.
pub fn nav(
    ui: &mut egui::Ui,
    colors: &Palette,
    glyph: Glyph,
    label: &str,
    current: bool,
    rail: bool,
) -> Response {
    let (response, _) = strip(ui, colors, label, current, ROW_HEIGHT);
    let line = response.rect;
    let icon = square(line, line.left() + 10.0, ICON);
    icons::glyph(ui, icon, glyph, colors.text);
    if rail {
        return response.on_hover_text(label);
    }
    let left = icon.right() + 10.0;
    text(ui, left, line.right(), line.center().y, label, colors.text);
    response
}

/// The logo is the button that shrinks and widens the sidebar; while the pointer or the focus
/// is on it, it shows which way it will go.
fn brand(ui: &mut egui::Ui, colors: &Palette, rail: &mut bool) {
    let label = if *rail {
        "Expand sidebar"
    } else {
        "Collapse sidebar"
    };
    ui.horizontal(|ui| {
        let (rect, response) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
        if response.hovered() || response.has_focus() {
            let arrow = if *rail { Glyph::Right } else { Glyph::Left };
            icons::glyph(ui, rect.shrink(8.0), arrow, colors.accent);
        } else {
            icons::logo(ui, rect.shrink(4.0));
        }
        if response.on_hover_text(label).clicked() {
            *rail = !*rail;
        }
        if !*rail {
            ui.strong("Credential Manager");
        }
    });
}

fn sidebar(
    ui: &mut egui::Ui,
    colors: &Palette,
    browser: &mut Browser,
    theme: Theme,
    lock_on_minimize: bool,
    busy: bool,
) -> Option<Action> {
    let width = if browser.rail {
        RAIL_WIDTH
    } else {
        SIDEBAR_WIDTH
    };
    let mut action = None;
    egui::Panel::left("sidebar")
        .resizable(false)
        .exact_size(width)
        .frame(Frame::new().fill(colors.surface).inner_margin(8))
        .show(ui, |ui| {
            if busy {
                ui.disable();
            }
            brand(ui, colors, &mut browser.rail);
            ui.add_space(8.0);
            let rail = browser.rail;
            let current = browser.page.nav();
            for (page, glyph, label) in [
                (Nav::Entries, Glyph::Entries, "Entries"),
                (Nav::Password, Glyph::Key, "Change password"),
                (Nav::Backup, Glyph::Backup, "Backup and restore"),
                (Nav::Install, Glyph::Drive, "Install to a drive"),
            ] {
                if nav(ui, colors, glyph, label, page == current, rail).clicked() {
                    action = Some(Action::Page(PageAction::Go(page)));
                }
            }
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                if nav(ui, colors, Glyph::Power, "Lock", false, rail).clicked() {
                    action = Some(Action::Lock);
                }
                let on = if lock_on_minimize { "On" } else { "Off" };
                let label = format!("Lock on minimize: {on}");
                if nav(ui, colors, Glyph::Minimize, &label, lock_on_minimize, rail).clicked() {
                    action = Some(Action::ToggleLockOnMinimize);
                }
                let label = format!("Theme: {theme:?}");
                if nav(ui, colors, theme_glyph(theme), &label, false, rail).clicked() {
                    action = Some(Action::NextTheme);
                }
                if nav(ui, colors, Glyph::Info, "About", false, rail).clicked() {
                    action = Some(Action::Page(PageAction::Show(Dialog::About)));
                }
                if nav(ui, colors, Glyph::Help, "Help", false, rail).clicked() {
                    action = Some(Action::Page(PageAction::Show(Dialog::Help)));
                }
            });
        });
    action
}

fn list(ui: &mut egui::Ui, colors: &Palette, browser: &mut Browser) -> Option<Action> {
    let mut action = None;
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("+ Add").clicked() {
                action = Some(Action::New);
            }
            let field = egui::TextEdit::singleline(&mut browser.query)
                .hint_text("Search name, username, email...")
                .desired_width(ui.available_width());
            let response = ui.add(field);
            if std::mem::take(&mut browser.focus_search) {
                response.request_focus();
            }
            response.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Search entries"));
            if response.changed() {
                action = Some(Action::Search);
            }
        });
    });
    Frame::new()
        .fill(colors.surface)
        .stroke(Stroke::new(1.0, colors.line))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(8)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            header(ui, colors, browser.rows.len());
            ui.separator();
            action = rows(ui, colors, browser).or(action.take());
        });
    action
}

fn rows(ui: &mut egui::Ui, colors: &Palette, browser: &mut Browser) -> Option<Action> {
    let searching = !browser.query.is_empty();
    if browser.rows.is_empty() {
        ui.label(if searching {
            "No entry matches this search."
        } else {
            "No entries yet. Add one with \"+ Add\"."
        });
        return None;
    }
    let mut action = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for group in groups(&browser.rows) {
            let first = &group[0];
            let grouped = !first.service.is_empty();
            let key = first.service.to_lowercase();
            // Groups stay open while searching, so a match is never hidden.
            let open = searching || !browser.folded.contains(&key);
            let clicked = grouped && group_row(ui, colors, group, open);
            // A click while searching would change nothing now and surprise later.
            if clicked && !searching && !browser.folded.remove(&key) {
                browser.folded.insert(key);
            }
            if !open {
                continue;
            }
            for row in group {
                action = entry_row(ui, colors, row, grouped).or(action.take());
            }
        }
    });
    action
}

/// The square in front of a name: the service's icon, or the first letter of `label`.
fn badge(ui: &egui::Ui, colors: &Palette, rect: Rect, icon: Option<&'static str>, label: &str) {
    let stroke = Stroke::new(1.0, colors.line);
    ui.painter()
        .rect(rect, 6.0, colors.surface, stroke, StrokeKind::Inside);
    match icon {
        Some(name) => icons::service(ui, rect.shrink(6.0), name, colors.accent),
        None => letter(ui, rect, label, colors.accent),
    }
}

/// The first letter of `label`, for an entry without a service icon.
pub fn letter(ui: &egui::Ui, rect: Rect, label: &str, color: Color32) {
    let first: String = label.chars().take(1).flat_map(char::to_uppercase).collect();
    let font = FontId::proportional(14.0);
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, first, font, color);
}

/// The header of one service's entries; true when clicked.
fn group_row(ui: &mut egui::Ui, colors: &Palette, group: &[Row], open: bool) -> bool {
    let first = &group[0];
    let label = format!("{} ({})", first.service, group.len());
    let (response, _) = strip(ui, colors, &label, false, ROW_HEIGHT);
    let line = response.rect;
    let mark = square(line, line.left() + 4.0, 14.0);
    let glyph = if open { Glyph::Down } else { Glyph::Right };
    icons::glyph(ui, mark, glyph, colors.muted);
    let area = square(line, mark.right() + 6.0, BADGE);
    badge(ui, colors, area, first.icon, &first.service);
    let left = area.right() + 10.0;
    text(ui, left, line.right(), line.center().y, &label, colors.text);
    response.clicked()
}

/// The left edge of the date column in a row or header that spans `line`.
fn date_left(line: Rect) -> f32 {
    line.right() - COPY - 12.0 - DATE_WIDTH
}

/// The column titles and the number of entries.
fn header(ui: &mut egui::Ui, colors: &Palette, count: usize) {
    let size = vec2(ui.available_width(), 20.0);
    let (line, _) = ui.allocate_exact_size(size, Sense::hover());
    let title = format!("Name ({})", count_label(count));
    let right = if line.width() < NARROW_ROW {
        line.right()
    } else {
        let left = date_left(line);
        text(
            ui,
            left,
            line.right(),
            line.center().y,
            "Updated (UTC)",
            colors.muted,
        );
        left - 8.0
    };
    text(
        ui,
        line.left(),
        right,
        line.center().y,
        &title,
        colors.muted,
    );
}

/// One entry: a click opens it, and its button copies without opening. In a group the header
/// already shows the icon.
fn entry_row(ui: &mut egui::Ui, colors: &Palette, row: &Row, grouped: bool) -> Option<Action> {
    let narrow = ui.available_width() < NARROW_ROW;
    let height = if narrow {
        NARROW_ROW_HEIGHT
    } else {
        ROW_HEIGHT
    };
    let (response, _) = strip(ui, colors, &row.name, false, height);
    let line = response.rect;
    let area = square(line, line.left() + 24.0, BADGE);
    if !grouped {
        badge(ui, colors, area, row.icon, &row.name);
    }
    let button = square(line, line.right() - COPY, COPY);
    let left = area.right() + 10.0;
    if narrow {
        let right = button.left() - 4.0;
        let middle = line.center().y;
        text(ui, left, right, middle - 9.0, &row.name, colors.text);
        text(ui, left, right, middle + 10.0, &row.updated, colors.muted);
    } else {
        let date = date_left(line);
        let middle = line.center().y;
        text(ui, left, date - 8.0, middle, &row.name, colors.text);
        text(ui, date, button.left(), middle, &row.updated, colors.muted);
    }
    let mut action = response.clicked().then(|| Action::Open(row.name.clone()));
    if let Some(which) = row.secret {
        // A child of its own, placed over the row: it takes its clicks and moves nothing.
        let builder = UiBuilder::new()
            .id_salt(("copy", &row.name))
            .max_rect(button);
        let label = format!("Copy {} of {}", detail::noun(which), row.name);
        let mut child = ui.new_child(builder);
        if icon_button(&mut child, colors, Glyph::Copy, &label).clicked() {
            action = Some(Action::CopyRow(row.name.clone(), which));
        }
    }
    action
}

#[cfg(test)]
mod tests;
