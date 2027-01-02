use super::*;

#[test]
fn a_new_panel_starts_from_the_defaults() {
    let panel = GeneratePanel::default();
    assert!(!panel.open);
    assert_eq!((panel.config.length, panel.pin_length), (20, 6));
    assert!(!panel.config.kanji && panel.config.kanji_count.is_none());
}

#[test]
fn opening_fills_the_field_with_the_chosen_kind() {
    let mut panel = GeneratePanel::default();
    let mut field = SecretInput::long();
    panel.open(Secret::Password, &mut field);
    assert_eq!(field.as_str().chars().count(), 20);
    panel.open(Secret::Pin, &mut field);
    assert_eq!(field.as_str().len(), 6);
    assert!(field.as_str().bytes().all(|b| b.is_ascii_digit()));
}

#[test]
fn a_refused_combination_keeps_the_field_and_says_why() {
    let mut panel = GeneratePanel::default();
    let mut field = SecretInput::long();
    field.set("kept");
    (panel.config.lower, panel.config.upper) = (false, false);
    (panel.config.digits, panel.config.symbols) = (false, false);
    panel.open(Secret::Password, &mut field);
    assert_eq!(field.as_str(), "kept");
    assert!(matches!(panel.result, Some(Err(_))));
}

#[test]
fn showing_the_options_leaves_the_field_alone() {
    let mut panel = GeneratePanel::default();
    let field = SecretInput::long();
    panel.toggle();
    assert!(panel.open && panel.result.is_none() && field.is_empty());
    panel.toggle();
    assert!(!panel.open);
}
