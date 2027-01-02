use super::*;

/// Relative luminance and contrast ratio as defined by WCAG.
fn luminance(color: Color32) -> f64 {
    let channel = |value: u8| {
        let c = f64::from(value) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

fn contrast(a: Color32, b: Color32) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn colours_keep_their_contrast() {
    for colors in [palette(false), palette(true)] {
        for background in [colors.bg, colors.surface] {
            for text in [colors.text, colors.muted, colors.accent, colors.danger] {
                assert!(
                    contrast(text, background) >= 4.5,
                    "{text:?} on {background:?}"
                );
            }
            assert!(contrast(colors.control, background) >= 3.0);
        }
        assert!(contrast(colors.on_accent, colors.accent) >= 4.5);
        assert!(contrast(colors.on_accent, colors.danger) >= 4.5);
    }
}

#[test]
fn the_embedded_fonts_cover_kana_and_every_joyo_kanji() {
    let ctx = egui::Context::default();
    install(&ctx);
    // Fonts are loaded at the start of a frame.
    ctx.run_ui(egui::RawInput::default(), |_| {})
        .textures_delta
        .clear();
    let fixed = concat!(
        "AZaz09!@#",
        "あんアンゐヱヵヶ、。\u{3099}\u{309A}\u{309F}\u{30A0}\u{30FF}",
        include_str!("../../generator/joyo_kanji.txt")
    );
    let text = [
        fixed,
        crate::generator::HIRAGANA,
        crate::generator::KATAKANA,
    ]
    .concat();
    for font in [
        egui::FontId::proportional(15.0),
        egui::FontId::monospace(15.0),
    ] {
        let missing: String = ctx.fonts_mut(|fonts| {
            text.chars()
                .filter(|c| !c.is_whitespace() && !fonts.has_glyph(&font, *c))
                .collect()
        });
        assert_eq!(missing, "", "{font:?}");
    }
}
