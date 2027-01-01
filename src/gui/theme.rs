// The soft Glacier palette (ROADMAP-V6, CP41) applied to egui's own widgets, and the embedded
// fonts (OFL 1.1, see docs/FONTS.md): Atkinson Hyperlegible Next, its Mono cut for secrets, IBM
// Plex Sans JP for Japanese, and five kana signs from BIZ UDPGothic. Nothing depends on the
// fonts of the computer.

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, Stroke, Theme};
use std::sync::Arc;

const SANS: (&str, &[u8]) = (
    "atkinson",
    include_bytes!("assets/AtkinsonHyperlegibleNext-Regular.ttf"),
);
const MONO: (&str, &[u8]) = (
    "atkinson-mono",
    include_bytes!("assets/AtkinsonHyperlegibleMono-Regular.ttf"),
);
const JAPANESE: (&str, &[u8]) = (
    "japanese",
    include_bytes!("assets/IBMPlexSansJP-Regular.ttf"),
);
const KANA_SIGNS: (&str, &[u8]) = ("kana-signs", include_bytes!("assets/BIZUDPGothic-Kana.ttf"));

const ROW_SPACING: f32 = 6.0;
const BUTTON_PADDING: egui::Vec2 = egui::vec2(12.0, 5.0);
/// The smallest height of anything that can be clicked.
const MIN_TARGET: f32 = 24.0;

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
    bg: rgb(0xe6eaf1),
    surface: rgb(0xf2f4f8),
    text: rgb(0x1c2433),
    muted: rgb(0x46526a),
    line: rgb(0xc9d1e0),
    control: rgb(0x5f6d87),
    accent: rgb(0x2c4fc4),
    on_accent: rgb(0xffffff),
    danger: rgb(0xa8201a),
};

const DARK: Palette = Palette {
    bg: rgb(0x131924),
    surface: rgb(0x1b2331),
    text: rgb(0xdde3ee),
    muted: rgb(0xa2adc2),
    line: rgb(0x2c374b),
    control: rgb(0x76859f),
    accent: rgb(0x8fabf5),
    on_accent: rgb(0x0c1530),
    danger: rgb(0xff9a8c),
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
        style.spacing.item_spacing = egui::vec2(8.0, ROW_SPACING);
        style.spacing.button_padding = BUTTON_PADDING;
        style.spacing.interact_size.y = MIN_TARGET;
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
    for (name, bytes) in [SANS, MONO, JAPANESE, KANA_SIGNS] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    // A character missing from the first font is taken from the next one.
    for (family, first) in [
        (FontFamily::Proportional, SANS),
        (FontFamily::Monospace, MONO),
    ] {
        let chain = [first, JAPANESE, KANA_SIGNS].map(|(name, _)| name.to_owned());
        fonts.families.insert(family, chain.to_vec());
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
