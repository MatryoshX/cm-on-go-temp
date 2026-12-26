// The Glacier palette (ROADMAP-V5, section 5) applied to egui's own widgets, and the embedded
// font. The font is Noto Sans JP (OFL 1.1, see docs/FONTS.md), so Japanese text looks the same
// as Latin text and nothing depends on the fonts of the computer.

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, Stroke, Theme};
use std::sync::Arc;

const FONT_NAME: &str = "noto-sans-jp";
const FONT: &[u8] = include_bytes!("assets/NotoSansJP-Regular.ttf");

pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub line: Color32,
    /// Borders of things that can be clicked or typed in.
    pub control: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub danger: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    let [_, r, g, b] = hex.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

const LIGHT: Palette = Palette {
    bg: rgb(0xf4f6fb),
    surface: rgb(0xffffff),
    text: rgb(0x141a26),
    muted: rgb(0x4a566b),
    line: rgb(0xd8deea),
    control: rgb(0x66748f),
    accent: rgb(0x2f55d4),
    on_accent: rgb(0xffffff),
    danger: rgb(0xb42318),
};

const DARK: Palette = Palette {
    bg: rgb(0x0b101a),
    surface: rgb(0x121a29),
    text: rgb(0xe6ebf5),
    muted: rgb(0x9fabc2),
    line: rgb(0x222d42),
    control: rgb(0x7484a3),
    accent: rgb(0x8aa8ff),
    on_accent: rgb(0x08122b),
    danger: rgb(0xff8f80),
};

pub fn palette(dark: bool) -> &'static Palette {
    if dark {
        &DARK
    } else {
        &LIGHT
    }
}

/// Sets the font, the text sizes, and both colour themes. Which theme is shown is chosen with
/// `Context::set_theme`.
pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    // Turns the embedded SVG pictures (see `icons`) into images.
    egui_extras::install_image_loaders(ctx);
    for theme in [Theme::Light, Theme::Dark] {
        ctx.set_visuals_of(theme, visuals(theme == Theme::Dark));
    }
    ctx.all_styles_mut(|style| {
        use egui::{FontId, TextStyle};
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(14.0, 6.0);
        for (text_style, size) in [
            (TextStyle::Heading, 22.0),
            (TextStyle::Body, 15.0),
            (TextStyle::Button, 15.0),
            (TextStyle::Small, 13.0),
        ] {
            style
                .text_styles
                .insert(text_style, FontId::proportional(size));
        }
    });
}

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::empty();
    fonts
        .font_data
        .insert(FONT_NAME.to_owned(), Arc::new(FontData::from_static(FONT)));
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.insert(family, vec![FONT_NAME.to_owned()]);
    }
    fonts
}

fn visuals(dark: bool) -> egui::Visuals {
    let colors = palette(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = colors.bg;
    visuals.window_fill = colors.surface;
    visuals.extreme_bg_color = colors.surface;
    visuals.weak_text_color = Some(colors.muted);
    visuals.error_fg_color = colors.danger;
    visuals.hyperlink_color = colors.accent;
    visuals.selection.bg_fill = colors.accent.gamma_multiply(0.3);
    visuals.selection.stroke = Stroke::new(1.0, colors.accent);

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.fg_stroke.color = colors.text;
    widgets.noninteractive.bg_stroke.color = colors.line;
    for (widget, border) in [
        (&mut widgets.inactive, colors.control),
        (&mut widgets.hovered, colors.accent),
        (&mut widgets.active, colors.accent),
        (&mut widgets.open, colors.accent),
    ] {
        widget.bg_fill = colors.surface;
        widget.weak_bg_fill = colors.surface;
        widget.bg_stroke = Stroke::new(1.0, border);
        widget.fg_stroke.color = colors.text;
    }
    visuals
}

#[cfg(test)]
mod tests;
