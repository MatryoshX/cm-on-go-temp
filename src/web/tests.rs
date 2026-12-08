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
    assert!(html.matches("class=\"secret\"").count() >= 7);
    assert!(ASSETS[2].2.contains("-webkit-text-security"));
}

#[test]
fn the_page_announces_its_closing_to_the_path_the_server_answers() {
    let script = ASSETS[1].2;
    assert!(script.contains(&format!("\"{CLOSED_PATH}\"")));
    // `pagehide` (not a visibility change, which a minimized window also triggers) with a request
    // that is allowed to outlive the page.
    assert!(script.contains("\"pagehide\""));
    assert!(script.contains("keepalive: true"));
    // No timer-based heartbeat: browsers slow down or freeze the timers of hidden windows.
    assert!(!script.contains("setInterval") && !script.contains("visibilitychange"));
    // A reload must have time to call the server again before the server gives up.
    assert!(schedule::CLOSE_GRACE >= Duration::from_secs(3));
    assert!(schedule::CLOSE_GRACE <= Duration::from_secs(10));
}

#[test]
fn the_closing_notice_is_not_use_of_the_vault() {
    let notice = Answer::closing_notice();
    assert!(notice.closing && !notice.active && !notice.quit);
    assert_eq!(notice.status, 200);
}
