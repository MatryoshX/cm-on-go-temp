// The pictures of the window: the service icons the web page also uses (icons.json), a few
// outlines of our own (docs/ICONS.md), and the logo. All of them are SVG embedded in the
// program, turned into images by egui_extras and coloured when they are painted.

use eframe::egui::{self, Color32, Image, Rect};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const SERVICES: &str = include_str!("../web/assets/icons.json");
const LOGO: &[u8] = include_bytes!("../web/assets/favicon.svg");

/// Names people use for a service that differ from the icon's name (same list as app.js, which
/// goes away in CP36).
const ALIASES: &[(&str, &str)] = &[
    ("fb", "facebook"),
    ("ig", "instagram"),
    ("insta", "instagram"),
    ("twitter", "x"),
    ("yt", "youtube"),
    ("youtu", "youtube"),
    ("googlemail", "gmail"),
    ("gdrive", "googledrive"),
    ("gcp", "googlecloud"),
    ("chrome", "googlechrome"),
    ("gmaps", "googlemaps"),
    ("appleid", "apple"),
    ("itunes", "apple"),
    ("wa", "whatsapp"),
    ("t", "telegram"),
    ("tg", "telegram"),
    ("epic", "epicgames"),
    ("psn", "playstation"),
    ("playstationnetwork", "playstation"),
    ("battlenet", "battledotnet"),
    ("blizzard", "battledotnet"),
    ("itchio", "itchdotio"),
    ("devto", "devdotto"),
    ("mozillafirefox", "firefox"),
    ("steamcommunity", "steam"),
    ("steampowered", "steam"),
    ("discordapp", "discord"),
    ("transferwise", "wise"),
    ("uplay", "ubisoft"),
    ("riot", "riotgames"),
    ("leagueoflegends", "riotgames"),
    ("cash", "cashapp"),
    ("duck", "duckduckgo"),
];

/// Labels that come before the top-level domain without naming the site (shopee.co.id).
const SECOND_LEVEL: &[&str] = &[
    "co", "com", "net", "org", "gov", "edu", "ac", "or", "go", "ne",
];

/// An outline drawn with strokes on a 24 x 24 grid.
#[derive(Clone, Copy, Debug)]
pub enum Glyph {
    Entries,
    Power,
    Monitor,
    Sun,
    Moon,
    Left,
    Right,
    Down,
    Up,
    Generate,
    Eye,
    EyeOff,
    Copy,
    Qr,
    Trash,
    Edit,
    Close,
    Key,
    Backup,
    Drive,
    Help,
    Info,
}

impl Glyph {
    fn path(self) -> &'static str {
        match self {
            Self::Entries => "M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01",
            Self::Power => "M12 3v9M6.4 6.4a8 8 0 1 0 11.2 0",
            Self::Monitor => "M3 4h18v12H3zM9 20h6M12 16v4",
            Self::Sun => "M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4",
            Self::Moon => "M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5z",
            Self::Left => "M15 6l-6 6 6 6",
            Self::Right => "M9 6l6 6-6 6",
            Self::Down => "M6 9l6 6 6-6",
            Self::Up => "M6 15l6-6 6 6",
            Self::Generate => "M20 11a8 8 0 1 0-2.3 6.3M20 5v6h-6",
            Self::Eye => "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12zM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0",
            Self::EyeOff => "M3 3l18 18M10.6 5.1A9.8 9.8 0 0 1 12 5c6.5 0 10 7 10 7a17 17 0 0 1-3.2 4.2M6.6 6.6A16.6 16.6 0 0 0 2 12s3.5 7 10 7a9.7 9.7 0 0 0 4.2-.9M9.9 9.9a3 3 0 0 0 4.2 4.2",
            Self::Copy => "M9 9h11v11H9zM5 15H4V4h11v1",
            Self::Qr => "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h2M20 14h1M14 17v4M17 18h4M17 21h4",
            Self::Trash => "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3",
            Self::Edit => "M4 20h4L19 9l-4-4L4 16zM13 7l4 4",
            Self::Close => "M6 6l12 12M18 6L6 18",
            Self::Key => "M12 15a4 4 0 1 1-8 0 4 4 0 0 1 8 0M11 12l8-8M16 7l3 3",
            Self::Backup => "M12 4v11M7 10l5 5 5-5M4 16v4h16v-4",
            Self::Drive => "M7 9h10v12H7zM9 9V3h6v6M11 5v1M13 5v1",
            Self::Help => "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.3-1 .9-1 1.7M12 17h.01",
            Self::Info => "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18M12 11v6M12 7h.01",
        }
    }
}

fn services() -> &'static BTreeMap<String, String> {
    static ICONS: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    // The file is part of the program and a test reads it, so it cannot fail here.
    ICONS.get_or_init(|| serde_json::from_str(SERVICES).unwrap_or_default())
}

fn named(name: &str) -> Option<&'static str> {
    services().get_key_value(name).map(|(key, _)| key.as_str())
}

/// Every service icon, sorted by name.
pub fn names() -> impl Iterator<Item = &'static str> {
    services().keys().map(String::as_str)
}

/// Lower case without spaces and punctuation: "Google Drive" becomes "googledrive".
pub fn slug(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

fn named_or_alias(slug: &str) -> Option<&'static str> {
    let alias = ALIASES.iter().find(|(from, _)| *from == slug);
    named(alias.map_or(slug, |(_, to)| *to))
}

/// The name of the site in an address: "gist.github.com/x" gives "github".
fn site_slug(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit('@').next().unwrap_or_default();
    let host = host.split(':').next().unwrap_or_default();
    let mut labels: Vec<&str> = host.split('.').collect();
    labels.pop();
    while labels.len() > 1
        && labels
            .last()
            .is_some_and(|label| SECOND_LEVEL.contains(label))
    {
        labels.pop();
    }
    slug(labels.last().copied().unwrap_or_default())
}

/// Which service icon an entry shows: the one chosen by hand, else the one the service's name
/// matches, else the one the website matches. `None`: a letter is shown instead.
pub fn resolve(chosen: &str, service: &str, url: &str) -> Option<&'static str> {
    named(chosen)
        .or_else(|| named_or_alias(&slug(service)))
        .or_else(|| named_or_alias(&site_slug(url)))
}

fn paint(ui: &egui::Ui, rect: Rect, uri: String, svg: String, color: Color32) {
    Image::from_bytes(uri, svg.into_bytes())
        .tint(color)
        .paint_at(ui, rect);
}

/// Paints a service icon; `name` comes from `resolve`.
pub fn service(ui: &egui::Ui, rect: Rect, name: &'static str, color: Color32) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let path = services().get(name).map_or("", String::as_str);
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="#fff"><path d="{path}"/></svg>"##
    );
    paint(ui, rect, format!("bytes://service/{name}.svg"), svg, color);
}

pub fn glyph(ui: &egui::Ui, rect: Rect, glyph: Glyph, color: Color32) {
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="{}"/></svg>"##,
        glyph.path()
    );
    paint(ui, rect, format!("bytes://glyph/{glyph:?}.svg"), svg, color);
}

pub fn logo(ui: &egui::Ui, rect: Rect) {
    Image::from_bytes("bytes://logo.svg", LOGO).paint_at(ui, rect);
}

#[cfg(test)]
mod tests;
