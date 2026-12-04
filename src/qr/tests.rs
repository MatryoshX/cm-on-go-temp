use super::*;

#[test]
fn modules_are_square_and_only_zeros_and_ones() {
    let (width, cells) = modules("abc123").unwrap();
    assert_eq!(width, 21); // QR version 1
    assert_eq!(cells.len(), width * width);
    assert!(cells.chars().all(|c| c == '0' || c == '1'));
    // Position pattern in the top-left corner: the first row starts with 7 dark modules.
    assert!(cells.starts_with("1111111"));
}

#[test]
fn different_content_gives_different_image() {
    assert_ne!(modules("one").unwrap().1, modules("two").unwrap().1);
}

#[test]
fn terminal_image_uses_two_module_rows_per_text_row() {
    let (width, _) = modules("abc123").unwrap();
    let image = terminal("abc123").unwrap();
    // A 4-module quiet zone on every side; two module rows per text row.
    assert_eq!(image.lines().count(), (width + 8).div_ceil(2));
    assert!(image.contains('\u{2588}'));
}

#[test]
fn text_that_is_too_long_is_rejected_with_a_message() {
    let error = modules(&"x".repeat(4000)).unwrap_err();
    assert!(error.contains("QR"));
    assert!(terminal(&"x".repeat(4000)).is_err());
}
