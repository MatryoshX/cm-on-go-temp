use super::*;

/// Runs one frame with the field shown in the clear and returns what egui asked to copy.
fn frame(ctx: &egui::Context, field: &mut SecretInput, events: Vec<egui::Event>) -> Vec<String> {
    let input = egui::RawInput {
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        field.show_as(ui, "Password", true);
    });
    output.textures_delta.clear();
    output
        .platform_output
        .commands
        .into_iter()
        .filter_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text),
            _ => None,
        })
        .collect()
}

// A copy made this way would stay on the clipboard; only the copy button clears itself.
#[test]
fn a_shown_secret_cannot_be_copied_or_cut_with_the_keyboard() {
    let ctx = egui::Context::default();
    let mut field = SecretInput::long();
    field.focus = true;
    frame(&ctx, &mut field, vec![]);
    frame(
        &ctx,
        &mut field,
        vec![egui::Event::Text("s3cret".to_owned())],
    );
    let select_all = egui::Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    };
    frame(&ctx, &mut field, vec![select_all]);
    for event in [egui::Event::Copy, egui::Event::Cut] {
        assert!(frame(&ctx, &mut field, vec![event]).is_empty());
    }
    assert_eq!(field.as_str(), "s3cret");
}

#[test]
fn two_fields_on_one_screen_stay_separate() {
    let ctx = egui::Context::default();
    let (mut first, mut second) = (SecretInput::focused(), SecretInput::default());
    for events in [vec![], vec![egui::Event::Text("abc".to_owned())]] {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            first.show(ui, "Password");
            second.show(ui, "Repeat");
        });
        output.textures_delta.clear();
    }
    assert_eq!((first.as_str(), second.as_str()), ("abc", ""));
}
