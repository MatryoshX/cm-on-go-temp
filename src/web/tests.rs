use super::*;

#[test]
fn all_fixed_headers_are_valid() {
    for (name, value) in SECURITY_HEADERS {
        header(name, value);
    }
    header("Content-Type", JSON);
    for (_, content_type, _) in ASSETS {
        header("Content-Type", content_type);
    }
}

#[test]
fn assets_load_no_external_sources() {
    for (path, _, body) in ASSETS {
        for forbidden in [
            "http://",
            "https://",
            "//cdn",
            "@import",
            "<link rel=\"preload\"",
        ] {
            assert!(!body.contains(forbidden), "{path} contains {forbidden}");
        }
    }
}

#[test]
fn page_uses_no_inline_script_or_style() {
    // The CSP forbids them; this test catches the mistake earlier.
    let html = ASSETS[0].2;
    assert!(!html.contains("style=") && !html.contains(" onclick="));
    assert_eq!(html.matches("<script").count(), 1);
    assert!(html.contains("<script src=\"/app.js\""));
}

#[test]
fn assets_do_not_use_inner_html() {
    // Entry contents (notes, URL, name) are untrusted; only textContent is used.
    assert!(!ASSETS[1].2.contains("innerHTML"));
}

#[test]
fn secret_fields_in_markup_are_not_type_password() {
    // The browser offers to save a password only from type="password" fields; app.js switches
    // back to type="password" if the browser cannot mask through CSS.
    let html = ASSETS[0].2;
    assert!(!html.contains("type=\"password\""));
    assert!(html.matches("class=\"secret\"").count() >= 5);
    assert!(ASSETS[2].2.contains("-webkit-text-security"));
}
