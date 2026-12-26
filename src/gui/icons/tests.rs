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
