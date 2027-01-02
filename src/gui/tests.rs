use super::*;

#[test]
fn the_crash_message_names_the_place_and_nothing_else() {
    let text = crash_text(Some((r"C:\Users\someone\registry\src\lib.rs", 7)));
    assert!(text.contains("(at lib.rs, line 7)"));
    assert!(!text.contains("someone"));
    assert!(!crash_text(None).contains("(at"));
}
