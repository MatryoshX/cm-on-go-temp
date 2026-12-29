use super::*;

#[test]
fn every_alias_points_to_an_icon() {
    for (from, to) in ALIASES {
        assert!(named(to).is_some(), "{from} -> {to}");
    }
}

#[test]
fn the_chosen_icon_wins_over_the_service_and_the_website() {
    assert_eq!(resolve("gitlab", "GitHub", ""), Some("gitlab"));
    assert_eq!(resolve("", "Git Hub", ""), Some("github"));
    assert_eq!(resolve("", "Twitter", ""), Some("x"));
    assert_eq!(
        resolve("", "", "https://me@gist.github.com:443/x?y"),
        Some("github")
    );
    assert_eq!(resolve("", "My bank", "example.invalid"), None);
}

#[test]
fn service_icons_are_embedded_and_well_formed() {
    assert!(SERVICES.len() < 280 * 1024, "{} bytes", SERVICES.len());
    assert!(services().len() >= 280 && services().contains_key("github"));
    for (name, path) in services() {
        assert_eq!(&slug(name), name);
        // Only SVG path data: it is placed inside an attribute of the drawing.
        assert!(path.starts_with(['M', 'm']), "{name}");
        assert!(
            path.chars()
                .all(|c| c.is_ascii_alphanumeric() || " ,.-".contains(c)),
            "{name}"
        );
    }
    for (from, _) in ALIASES {
        assert!(named(from).is_none(), "{from} is an icon itself");
    }
}

#[test]
fn the_logo_is_a_drawing_that_loads_nothing() {
    let svg = std::str::from_utf8(LOGO)
        .unwrap()
        .replace("http://www.w3.org/2000/svg", "");
    assert!(svg.starts_with("<svg "));
    for forbidden in [
        "<script",
        "<style",
        "<image",
        "<foreignObject",
        "href",
        "http",
    ] {
        assert!(!svg.contains(forbidden), "the logo contains {forbidden}");
    }
}
