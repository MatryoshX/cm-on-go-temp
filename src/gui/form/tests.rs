use super::*;
use crate::vault::Entry;
use zeroize::Zeroizing;

fn stored() -> Entry {
    let secret = |text: &str| Zeroizing::new(text.to_owned());
    let mut entry = Entry::new(
        "Bank".to_owned(),
        "Acme",
        "walker".to_owned(),
        secret("old-password"),
        "https://example.org".to_owned(),
        "line one\r\nline two".to_owned(),
        1,
    );
    entry.set_pin(secret("1234"));
    entry
}

#[test]
fn an_untouched_form_changes_nothing() {
    let form = EntryForm::edit(&stored());
    assert!(!form.changed());
    let edit = form.edits();
    for field in [
        edit.rename,
        edit.service,
        edit.username,
        edit.email,
        edit.url,
        edit.notes,
        edit.icon,
    ] {
        assert!(field.is_none());
    }
    for secret in [edit.password, edit.pin, edit.secret_key] {
        assert!(secret.value.is_empty() && !secret.clear);
    }
}

#[test]
fn only_what_differs_is_sent() {
    let mut form = EntryForm::edit(&stored());
    form.fields.username = "rider".to_owned();
    form.remove[index(Secret::Pin)] = true;
    let edit = form.edits();
    assert_eq!(edit.username.as_deref(), Some("rider"));
    assert!(edit.notes.is_none());
    assert!(edit.pin.clear && !edit.password.clear);
}

#[test]
fn an_entry_opens_on_the_first_secret_it_has() {
    let mut entry = stored();
    assert_eq!(EntryForm::edit(&entry).kind, Secret::Password);
    entry.set_password(Zeroizing::default());
    assert_eq!(EntryForm::edit(&entry).kind, Secret::Pin);
    assert_eq!(EntryForm::add().kind, Secret::Password);
}

#[test]
fn closing_asks_only_when_something_would_be_lost() {
    let mut form = EntryForm::add();
    assert!(matches!(form.back(), Some(FormAction::Close)));

    form.fields.name = "Bank".to_owned();
    assert!(form.back().is_none() && form.asking);
    // A second Esc goes back to editing; it never discards.
    assert!(form.back().is_none() && !form.asking);
}

#[test]
fn back_closes_the_icon_picker_first() {
    let mut form = EntryForm::add();
    form.picker = Some(String::new());
    assert!(form.back().is_none());
    assert!(form.picker.is_none() && !form.asking);
}
