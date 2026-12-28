use super::*;
use crate::gui::theme;

#[test]
fn only_numbers_in_range_are_taken_from_typing() {
    let range = 4..=256;
    assert_eq!(parse("20", &range), Some(20));
    for text in ["", "2", "257", "-5", "x"] {
        assert_eq!(parse(text, &range), None, "{text}");
    }
}

#[test]
fn stepping_stops_at_both_ends() {
    let range = 4..=256;
    assert_eq!(step(20, 1, &range), 21);
    assert_eq!(step(4, -1, &range), 4);
    assert_eq!(step(256, 1, &range), 256);
}

fn frame(ctx: &egui::Context, value: &mut usize, events: Vec<egui::Event>) -> bool {
    let input = egui::RawInput {
        events,
        ..Default::default()
    };
    let mut changed = false;
    let mut output = ctx.run_ui(input, |ui| {
        changed = show(ui, theme::palette(false), "Length", value, 4..=256);
    });
    output.textures_delta.clear();
    changed
}

fn key(key: Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn the_arrow_keys_step_the_focused_box() {
    let ctx = egui::Context::default();
    theme::install(&ctx);
    let mut value = 20;
    frame(&ctx, &mut value, vec![]);
    // Tab gives the box, the first thing that can be focused, the keyboard.
    frame(&ctx, &mut value, vec![key(Key::Tab)]);
    frame(&ctx, &mut value, vec![]);
    assert!(frame(&ctx, &mut value, vec![key(Key::ArrowUp)]));
    assert_eq!(value, 21);
    assert!(frame(&ctx, &mut value, vec![key(Key::ArrowDown)]));
    assert_eq!(value, 20);
}
