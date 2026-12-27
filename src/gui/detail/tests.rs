use super::*;

fn entry() -> Entry {
    let mut entry = Entry::new(
        "bank".to_owned(),
        "",
        String::new(),
        Zeroizing::new("hunter2-hunter2".to_owned()),
        String::new(),
        String::new(),
        0,
    );
    entry.set_secret_key("0123456789");
    entry
}

#[test]
fn only_the_secrets_an_entry_has_get_a_row() {
    let detail = Detail::new(&entry(), None);
    assert!(matches!(
        detail.secrets[..],
        [Secret::Password, Secret::Key]
    ));
}

#[test]
fn what_is_shown_hides_itself_in_time() {
    let mut detail = Detail::new(&entry(), None);
    let now = Instant::now();
    let value = Zeroizing::new("x".to_owned());
    detail.show_secret(Shown::Value(Secret::Password, value), now);
    assert_eq!(detail.expire(now), Some(now + REVEAL_TIME));
    assert_eq!(detail.expire(now + REVEAL_TIME), None);
    assert!(!detail.is_revealed(Secret::Password));

    detail.show_secret(Shown::Qr(1, Zeroizing::new("1".to_owned())), now);
    assert_eq!(detail.expire(now + REVEAL_TIME), Some(now + QR_TIME));
    assert_eq!(detail.expire(now + QR_TIME), None);
}

#[test]
fn a_secret_key_is_shown_in_groups() {
    assert_eq!(grouped("0123456789").as_str(), "0123 4567 89");
    assert_eq!(grouped("0123").as_str(), "0123");
}

#[test]
fn escape_first_backs_out_of_the_delete_question() {
    let ctx = egui::Context::default();
    super::super::theme::install(&ctx);
    let mut detail = Detail::new(&entry(), None);
    detail.confirming = true;
    let escape = egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let colors = super::super::theme::palette(true);
    let mut action = None;
    // The window has to be on screen before it can react to a key.
    for events in [vec![], vec![escape]] {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| action = detail.show(ui.ctx(), colors, None));
        output.textures_delta.clear();
    }
    assert!(action.is_none());
    assert!(!detail.confirming);
}
