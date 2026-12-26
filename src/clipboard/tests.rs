use super::test_support::Fake;
use super::*;

fn setup() -> (Clipboard, Fake, Instant) {
    let fake = Fake::default();
    let clipboard = Clipboard::with_board(Box::new(fake.clone()), Duration::from_secs(20));
    (clipboard, fake, Instant::now())
}

#[test]
fn copy_is_cleared_after_its_time() {
    let (mut clipboard, fake, start) = setup();
    clipboard.copy("secret", start).unwrap();
    assert_eq!(fake.0.lock().unwrap().as_deref(), Some("secret"));
    assert_eq!(clipboard.due(), Some(start + Duration::from_secs(20)));

    // Not yet time: nothing changes.
    let early = start + Duration::from_secs(19);
    assert_eq!(clipboard.clear_if_due(early), Ok(false));
    assert_eq!(fake.0.lock().unwrap().as_deref(), Some("secret"));

    let on_time = start + Duration::from_secs(20);
    assert_eq!(clipboard.clear_if_due(on_time), Ok(true));
    assert_eq!(*fake.0.lock().unwrap(), None);
    assert_eq!(clipboard.due(), None);
}

#[test]
fn content_replaced_by_the_user_is_left_alone() {
    let (mut clipboard, fake, start) = setup();
    clipboard.copy("secret", start).unwrap();
    *fake.0.lock().unwrap() = Some("something else".to_string());

    assert_eq!(clipboard.clear_now(), Ok(false));
    assert_eq!(fake.0.lock().unwrap().as_deref(), Some("something else"));
    assert_eq!(clipboard.due(), None);
}

#[test]
fn new_copy_replaces_the_old_schedule() {
    let (mut clipboard, fake, start) = setup();
    clipboard.copy("one", start).unwrap();
    let later = start + Duration::from_secs(10);
    clipboard.copy("two", later).unwrap();

    assert_eq!(clipboard.due(), Some(later + Duration::from_secs(20)));
    assert_eq!(clipboard.clear_now(), Ok(true));
    assert_eq!(*fake.0.lock().unwrap(), None);
}

#[test]
fn without_a_copy_nothing_is_cleared() {
    let (mut clipboard, fake, _) = setup();
    *fake.0.lock().unwrap() = Some("user's own".to_string());
    assert_eq!(clipboard.clear_now(), Ok(false));
    assert_eq!(fake.0.lock().unwrap().as_deref(), Some("user's own"));
}
