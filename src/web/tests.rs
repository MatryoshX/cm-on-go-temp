use super::*;

const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";

fn find(path: &str) -> &'static Asset {
    ASSETS
        .iter()
        .find(|(asset_path, _, _)| *asset_path == path)
        .unwrap_or_else(|| panic!("no asset {path}"))
}

/// The text of a text asset (HTML, script, style sheet).
fn text(path: &str) -> &'static str {
    std::str::from_utf8(find(path).2).unwrap()
}

/// The pages of the application (the licence text is not part of them: it names web addresses).
fn page_assets() -> impl Iterator<Item = (&'static str, &'static str)> {
    ["/", "/app.js", "/style.css"]
        .into_iter()
        .map(|path| (path, text(path)))
}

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

/// The files are built into the program as they are on disk, so a CRLF checkout would ship (and
/// test) other bytes than an LF one. `.gitattributes` prevents that.
#[test]
fn text_assets_have_unix_line_endings() {
    for (path, content_type, body) in ASSETS {
        assert!(
            content_type == FONT || !body.contains(&b'\r'),
            "{path} has CRLF line endings"
        );
    }
}

#[test]
fn assets_load_no_external_sources() {
    for (path, body) in page_assets() {
        // The namespace of SVG elements is a name, not an address the browser loads.
        let body = body.replace(SVG_NAMESPACE, "");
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
    let html = text("/");
    assert!(!html.contains("style=") && !html.contains(" onclick="));
    assert_eq!(html.matches("<script").count(), 1);
    assert!(html.contains("<script src=\"/app.js\""));
}

#[test]
fn assets_do_not_use_inner_html() {
    // Entry contents (notes, URL, name) are untrusted; only textContent is used.
    assert!(!text("/app.js").contains("innerHTML"));
}

#[test]
fn secret_fields_in_markup_are_not_type_password() {
    // The browser offers to save a password only from type="password" fields; app.js switches
    // back to type="password" if the browser cannot mask through CSS.
    let html = text("/");
    assert!(!html.contains("type=\"password\""));
    assert!(html.matches("class=\"secret\"").count() >= 7);
    assert!(text("/style.css").contains("-webkit-text-security"));
}

#[test]
fn the_page_announces_its_closing_to_the_path_the_server_answers() {
    let script = text("/app.js");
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

#[test]
fn every_font_the_style_sheet_asks_for_is_embedded() {
    let css = text("/style.css");
    let asked: Vec<&str> = css
        .split("url(")
        .skip(1)
        .filter_map(|rest| rest.split(')').next())
        .collect();
    assert!(asked.len() >= 11);
    for path in &asked {
        assert_eq!(find(path).1, FONT, "{path}");
        assert!(
            find(path).2.starts_with(b"wOF2"),
            "{path} is not a woff2 file"
        );
    }
    // Only the fonts of the style sheet and the licence text live under /fonts/.
    let fonts = ASSETS
        .iter()
        .filter(|(p, _, _)| p.starts_with("/fonts/"))
        .count();
    assert_eq!(fonts, asked.len() + 1);
    assert!(text("/fonts/OFL.txt").contains("SIL OPEN FONT LICENSE"));
    assert!(SECURITY_HEADERS[0].1.contains("font-src 'self'"));
}

#[test]
fn the_csp_names_only_this_server_for_every_kind_of_content() {
    // CP14 added `img-src 'self'` for the icon and nothing else (ROADMAP-V3, section 9).
    let csp = SECURITY_HEADERS[0].1;
    assert!(csp.starts_with("default-src 'none';"));
    assert!(csp.contains("img-src 'self'"));
    for forbidden in ["data:", "blob:", "http", "*", "unsafe"] {
        assert!(!csp.contains(forbidden), "the CSP contains {forbidden}");
    }
}

#[test]
fn the_page_is_named_and_links_to_an_icon_that_is_plain_svg() {
    let html = text("/");
    assert!(html.contains("<title>Credential Manager</title>"));
    assert!(html.contains("<link rel=\"icon\" type=\"image/svg+xml\" href=\"/favicon.svg\">"));
    // One logo on the unlock page and one in the sidebar.
    assert_eq!(
        html.matches("<img class=\"logo\" src=\"/favicon.svg\"")
            .count(),
        2
    );

    let (_, content_type, _) = find("/favicon.svg");
    assert_eq!(*content_type, SVG);
    // The icon is a drawing only: nothing in it runs, loads, or links to anything.
    let svg = text("/favicon.svg").replace(SVG_NAMESPACE, "");
    assert!(svg.starts_with("<svg "));
    for forbidden in [
        "<script",
        "<style",
        "<image",
        "<foreignObject",
        "href",
        "http",
    ] {
        assert!(!svg.contains(forbidden), "the icon contains {forbidden}");
    }
}

/// A colour "#rrggbb" as red, green, blue in 0..=255.
fn rgb(hex: &str) -> [f64; 3] {
    let value = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap();
    [16, 8, 0].map(|shift| f64::from((value >> shift) & 0xff))
}

/// WCAG relative luminance.
fn luminance(color: [f64; 3]) -> f64 {
    let [r, g, b] = color.map(|c| {
        let c = c / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The light and dark value of a palette token such as `--text: light-dark(#111111, #eeeeee);`.
fn token(name: &str) -> [[f64; 3]; 2] {
    let line = text("/style.css")
        .lines()
        .find_map(|l| l.trim().strip_prefix(&format!("--{name}: light-dark(")))
        .unwrap_or_else(|| panic!("no token --{name}"));
    let colors = line
        .trim_end_matches(");")
        .split(", ")
        .map(rgb)
        .collect::<Vec<_>>();
    [colors[0], colors[1]]
}

#[test]
fn text_and_controls_have_enough_contrast_in_both_themes() {
    // (foreground, background, minimum): 4.5 for text, 3 for the outline of a control.
    let pairs = [
        ("text", "bg", 4.5),
        ("text", "surface", 4.5),
        ("muted", "bg", 4.5),
        ("muted", "surface", 4.5),
        ("accent", "bg", 4.5),
        ("accent", "surface", 4.5),
        ("on-accent", "accent", 4.5),
        ("danger", "bg", 4.5),
        ("danger", "surface", 4.5),
        ("control", "bg", 3.0),
        ("control", "surface", 3.0),
        // The colours of the letter that stands in for a missing icon (CP18).
        ("tone-1", "surface", 4.5),
        ("tone-2", "surface", 4.5),
        ("tone-3", "surface", 4.5),
        ("tone-4", "surface", 4.5),
        ("tone-5", "surface", 4.5),
    ];
    for (theme, name) in ["light", "dark"].iter().enumerate() {
        for (front, back, minimum) in pairs {
            let ratio = contrast(token(front)[theme], token(back)[theme]);
            assert!(
                ratio >= minimum,
                "{name}: --{front} on --{back} is {ratio:.2}"
            );
        }
    }
}

/// The text of every `<button ...>` start tag of the page, without the angle brackets.
fn button_tags(html: &str) -> impl Iterator<Item = &str> {
    html.split("<button")
        .skip(1)
        .filter_map(|rest| rest.split('>').next())
}

#[test]
fn every_icon_exists_and_every_button_with_one_has_a_tooltip_and_a_name() {
    let (html, script) = (text("/"), text("/app.js"));
    let mut with_icon = 0;
    for tag in button_tags(html).filter(|tag| tag.contains("data-icon=\"")) {
        with_icon += 1;
        assert!(tag.contains("title=\""), "no tooltip: <button{tag}>");
        // A "nav" button is named by its visible label; any other icon button by aria-label.
        assert!(
            tag.contains("class=\"nav\"") || tag.contains("aria-label=\""),
            "no name: <button{tag}>"
        );
        let name = tag.split("data-icon=\"").nth(1).unwrap();
        let name = name.split('"').next().unwrap();
        assert!(
            script.contains(&format!("\n  {name}: \"")),
            "no icon named {name}"
        );
    }
    assert!(with_icon >= 18, "{with_icon} icon buttons");
}

#[test]
fn search_and_add_live_only_on_the_entries_page() {
    let html = text("/");
    let start = html.find("<section id=\"entries\"").unwrap();
    let end = start + html[start..].find("</section>").unwrap();
    for id in ["search", "btn-add", "list", "detail"] {
        let at = html.find(&format!("id=\"{id}\"")).unwrap();
        assert!(start < at && at < end, "{id} is outside the entries page");
    }
    // Every other page is a page of its own, never beside the list.
    for id in ["form", "passwd", "backup", "install"] {
        let at = html.find(&format!("id=\"{id}\"")).unwrap();
        assert!(at > end, "{id} is inside the entries page");
        assert!(html[at..].starts_with(&format!("id=\"{id}\" class=\"page narrow\"")));
    }
}

#[test]
fn the_generator_lives_in_the_entry_form_with_one_chip_per_option() {
    let (html, script) = (text("/"), text("/app.js"));
    // CP16 removed the Generator page and its menu entry (ROADMAP-V3, requests 4 and 7).
    for gone in [
        "id=\"generator\"",
        "data-page=\"generator\"",
        "g-kind",
        "Kind",
        "g-copy",
    ] {
        assert!(!html.contains(gone), "the page still contains {gone}");
    }
    assert!(!script.contains("\"generator\""));

    // The length box is outside the entry form's validation, or an out-of-range length would
    // silently stop the entry from being saved.
    assert!(html.contains("id=\"g-length\" form=\"no-form\""));

    let form = html.find("id=\"form\"").unwrap();
    let panel = html.find("id=\"gen-panel\"").unwrap();
    let next_page = html.find("id=\"passwd\"").unwrap();
    assert!(
        form < panel && panel < next_page,
        "the panel is not in the form"
    );

    // One chip for each character type (CP22 removed "Easy to type"); each explains itself in a
    // tooltip and says whether it starts on.
    let chips: Vec<&str> = html.split("data-chip=\"").skip(1).collect();
    assert_eq!(chips.len(), 7);
    for chip in chips {
        let tag = chip.split('>').next().unwrap();
        assert!(
            tag.contains("title=\"") && tag.contains("aria-pressed=\""),
            "{tag}"
        );
    }
}

#[test]
fn one_type_chooses_between_password_pin_and_secret_key() {
    let (html, script, css) = (text("/"), text("/app.js"), text("/style.css"));
    // CP22 (ROADMAP-V4, requests 8 and 11): one select in the form replaces the generator's own
    // Type box and the always-visible secret key field.
    let select = html.find("id=\"f-type\"").unwrap();
    let options = html[select..].split("</select>").next().unwrap();
    for value in ["password", "pin", "key"] {
        assert!(
            options.contains(&format!("<option value=\"{value}\">")),
            "{value}"
        );
    }
    // The type comes before the field it chooses; the key field starts hidden because the form
    // opens on a password.
    let order: Vec<usize> = [
        "id=\"f-type\"",
        "id=\"f-password-field\"",
        "id=\"gen-panel\"",
        "id=\"f-key-field\"",
    ]
    .iter()
    .map(|id| html.find(id).unwrap())
    .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{order:?}");
    let key_field = &html[order[3]..];
    assert!(key_field.split('>').next().unwrap().contains("hidden"));
    // A PIN is the same field with another label, so the label has an id the script can change.
    assert!(html.contains("id=\"f-password-label\""));

    // "Easy to type" is gone from the page, the script, and the request it sends.
    for gone in [
        "g-type",
        "g-preview",
        "typing",
        "Easy to type",
        "no_ambiguous",
        "request.group",
    ] {
        assert!(
            !html.contains(gone) && !script.contains(gone),
            "still there: {gone}"
        );
    }
    assert!(!css.contains("gen-row"));

    // The options are one grid of equal cells, four to a row.
    let chips = css
        .lines()
        .find(|line| line.starts_with(".chips {"))
        .unwrap();
    assert!(
        chips.contains("grid-template-columns: repeat(4, minmax(0, 1fr))"),
        "{chips}"
    );
}

#[test]
fn the_secret_key_has_its_own_masked_field_and_rows() {
    let (html, script) = (text("/"), text("/app.js"));
    let form = html.find("id=\"form\"").unwrap();
    let key = html.find("id=\"f-key\"").unwrap();
    let next_page = html.find("id=\"passwd\"").unwrap();
    assert!(
        form < key && key < next_page,
        "the key field is not in the form"
    );

    // Masked like the password field, and not offered to a browser's password saving.
    let tag = html[key..].split('>').next().unwrap();
    for needed in ["class=\"secret\"", "autocomplete=\"off\"", "data-1p-ignore"] {
        assert!(tag.contains(needed), "{tag}");
    }
    for id in ["d-key-row", "d-key-reveal", "d-key-copy", "f-key-clear"] {
        assert!(html.contains(&format!("id=\"{id}\"")), "{id}");
    }
    // The key is fetched only when asked for, and a key-only entry can be saved without a password.
    assert!(script.contains("/api/secret-key"));
    assert!(!script.contains("required = !editing"));
}

#[test]
fn the_large_text_view_is_gone_with_its_code_and_colours() {
    // CP15 removed it (ROADMAP-V3, request 9); the password is still shown in the detail panel.
    for (path, body) in page_assets() {
        for removed in ["d-big", "renderBig", "--digit", "--symbol", "Large text"] {
            assert!(!body.contains(removed), "{path} still contains {removed}");
        }
    }
}

#[test]
fn the_hidden_attribute_wins_over_the_display_rules() {
    // Without this rule `#app-view { display: grid }` would show the vault page on the unlock page.
    assert!(text("/style.css").contains("[hidden] { display: none !important; }"));
}

#[test]
fn colours_are_only_defined_in_the_palette_block() {
    // Everything else uses var(--token); only the shadow and the dialog backdrop are plain black.
    let css = text("/style.css");
    let outside = css.split("--font:").nth(1).unwrap();
    for part in outside.split('#').skip(1) {
        let word: String = part
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        let is_colour =
            word.chars().all(|c| c.is_ascii_hexdigit()) && [3, 4, 6, 8].contains(&word.len());
        assert!(
            !is_colour || ["0004", "0008"].contains(&word.as_str()),
            "#{word}"
        );
    }
}

#[test]
fn service_icons_are_embedded_and_well_formed() {
    let (_, content_type, body) = find("/icons.json");
    assert_eq!(*content_type, JSON);
    assert!(body.len() < 280 * 1024, "{} bytes", body.len());
    let icons: std::collections::BTreeMap<String, String> = serde_json::from_slice(body).unwrap();
    assert!(icons.len() >= 280 && icons.contains_key("github"));
    for (slug, path) in &icons {
        // The page looks a service up by its name without spaces and punctuation, in lower case.
        assert!(
            slug.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
            "{slug}"
        );
        // Only SVG path data: the page hands it to the `d` attribute and nothing else.
        assert!(path.starts_with(['M', 'm']), "{slug}");
        assert!(
            path.chars()
                .all(|c| c.is_ascii_alphanumeric() || " ,.-".contains(c)),
            "{slug}"
        );
    }
}

#[test]
fn the_page_draws_icons_through_the_dom_and_never_by_prototype_lookup() {
    // `icons["constructor"]` would find a function; only the icons' own names may match.
    assert!(text("/app.js").contains("Object.hasOwn(icons"));
}

/// The `name: "icon"` pairs of the `ALIASES` table in the script.
fn aliases() -> Vec<(&'static str, &'static str)> {
    let script = text("/app.js");
    let start = script.find("const ALIASES = {\n").unwrap() + "const ALIASES = {\n".len();
    let table = &script[start..start + script[start..].find("\n};").unwrap()];
    table
        .lines()
        .map(|line| {
            let (name, target) = line.trim().trim_end_matches(',').split_once(": ").unwrap();
            (name, target.trim_matches('"'))
        })
        .collect()
}

#[test]
fn every_alias_names_an_icon_and_is_not_an_icon_itself() {
    let (_, _, body) = find("/icons.json");
    let icons: std::collections::BTreeMap<String, String> = serde_json::from_slice(body).unwrap();
    let aliases = aliases();
    assert!(aliases.len() >= 30);
    for (name, target) in aliases {
        assert!(icons.contains_key(target), "{name} points at {target}");
        // An alias that is also an icon would never be used: the icon wins.
        assert!(!icons.contains_key(name), "{name} is an icon of its own");
        assert!(
            name.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
            "{name}"
        );
    }
}

#[test]
fn secrets_and_edit_buttons_are_icons_and_the_form_has_an_icon_picker() {
    let (html, script) = (text("/"), text("/app.js"));
    // CP18 (ROADMAP-V3, request 5): these buttons no longer carry words; their names are
    // aria-labels and tooltips, which the test above checks.
    for id in [
        "d-reveal",
        "d-copy",
        "d-qr-btn",
        "d-key-reveal",
        "d-key-copy",
        "d-edit",
        "d-delete",
        "f-show",
        "f-key-show",
    ] {
        let at = html.find(&format!("id=\"{id}\"")).unwrap();
        let tag = html[at..].split("</button>").next().unwrap();
        assert!(tag.contains("data-icon=\""), "{id} has no icon");
        assert!(tag.ends_with('>'), "{id} still has text: {tag}");
    }
    // A button that toggles must change its name with its icon, never its text.
    assert!(
        !script.contains("textContent = \"Show\"") && !script.contains("textContent = \"Hide\"")
    );

    // The picker is in the entry form, and its search box is outside the form's own fields so
    // that Enter in it cannot save the entry.
    let form = html.find("id=\"form\"").unwrap();
    let panel = html.find("id=\"icon-panel\"").unwrap();
    let next_page = html.find("id=\"passwd\"").unwrap();
    assert!(form < panel && panel < next_page);
    assert!(html.contains("id=\"icon-search\" form=\"no-form\""));
    // What the page sends is what the server stores, and "Automatic" is the empty icon.
    assert!(script.contains("icon: chosenIcon"));
    assert!(script.contains("chosenIcon = \"\""));
}

#[test]
fn motion_stops_when_the_system_asks_for_less() {
    let css = text("/style.css");
    let reduced = css.split("prefers-reduced-motion: reduce").nth(1).unwrap();
    assert!(reduced.contains("animation: none !important"));
    assert!(reduced.contains("transition: none !important"));
}

#[test]
fn the_logo_folds_the_sidebar() {
    let html = text("/");
    let tag = button_tags(html)
        .find(|tag| tag.contains("id=\"btn-rail\""))
        .unwrap();
    for needed in ["aria-label=\"", "title=\"", "aria-expanded=\""] {
        assert!(tag.contains(needed), "{tag}");
    }
    let button = html.split("id=\"btn-rail\"").nth(1).unwrap();
    assert!(button.split("</button>").next().unwrap().contains("logo"));
}

#[test]
fn folding_the_sidebar_fades_the_labels_without_moving_anything() {
    let css = text("/style.css");
    // A label that could wrap, or a row that turned into a column, would jump during the slide.
    assert!(css.contains("#sidebar .label { white-space: nowrap;"));
    assert!(css.contains(".rail #sidebar .label { opacity: 0; }"));
    for moving in [".rail .nav", ".rail .brand", ".rail #sidebar {"] {
        assert!(!css.contains(moving), "the rail still moves {moving}");
    }
}

#[test]
fn the_theme_is_picked_with_one_icon_button_per_choice() {
    let html = text("/");
    let choices: Vec<&str> = button_tags(html)
        .filter_map(|tag| tag.split("data-choice=\"").nth(1))
        .filter_map(|rest| rest.split('"').next())
        .collect();
    assert_eq!(choices, ["system", "light", "dark"]);
    assert!(!html.contains("<select id=\"theme\""));
}

#[test]
fn the_page_is_drawn_at_nine_tenths_of_the_browser_size() {
    // Every size in the style sheet is in rem, so this one rule scales the whole page.
    assert!(text("/style.css").contains("html { font-size: 90%; }"));
}

#[test]
fn controls_follow_the_palette_and_the_dropdown_falls_back_gracefully() {
    let css = text("/style.css");
    // CP23 (ROADMAP-V4): scrollbar, file button, and number box are drawn in palette tokens.
    assert!(css.contains("scrollbar-color: var(--control)"));
    assert!(css.contains("::file-selector-button"));
    assert!(css.contains("input[type=\"number\"] { appearance: textfield;"));
    // The styled dropdown sits inside @supports, so a browser without it keeps its own list.
    let supported = css
        .split("@supports (appearance: base-select)")
        .nth(1)
        .unwrap();
    for needed in ["::picker(select)", "option:checked", "var(--accent)"] {
        assert!(supported.contains(needed), "missing {needed}");
    }
    assert!(!css
        .split("@supports (appearance: base-select)")
        .next()
        .unwrap()
        .contains("::picker"));
}

#[test]
fn length_has_a_minus_and_a_plus_that_step_the_box() {
    let (html, script) = (text("/"), text("/app.js"));
    for id in ["g-less", "g-more"] {
        let at = html.find(&format!("id=\"{id}\"")).unwrap();
        let tag = html[at..].split("</button>").next().unwrap();
        assert!(tag.contains("data-icon=\""), "{id} has no icon");
    }
    // The buttons move the box by its own step, so min and max still hold.
    assert!(script.contains("\"stepDown\"") && script.contains("\"stepUp\""));
    let less = html.find("id=\"g-less\"").unwrap();
    let input = html.find("id=\"g-length\"").unwrap();
    let more = html.find("id=\"g-more\"").unwrap();
    assert!(less < input && input < more);
}

#[test]
fn detail_buttons_sit_in_the_head_and_beside_the_value_they_act_on() {
    let (html, css) = (text("/"), text("/style.css"));
    let head = html.find("class=\"panel-head\"").unwrap();
    let list = html.find("id=\"d-pw-label\"").unwrap();
    for id in ["d-name", "d-edit", "d-delete"] {
        let at = html.find(&format!("id=\"{id}\"")).unwrap();
        assert!(head < at && at < list, "{id} is not in the panel head");
    }
    // Each secret's buttons live in the same row as its value, and the label centres on it.
    for row in ["d-pw-row", "d-key-row"] {
        let at = html.find(&format!("id=\"{row}\"")).unwrap();
        let block = html[at..].split("</dd>").next().unwrap();
        assert!(block.contains("row-actions"), "{row} has no button group");
    }
    assert!(css.contains("#d-pw-label, #d-pin-label, #d-key-label { align-self: center; }"));
}

#[test]
fn the_browser_never_spell_checks_what_is_typed() {
    // An online spell checker would send the text of a field to its server.
    let page = include_str!("assets/index.html");
    assert!(page.contains(r#"<html lang="en" spellcheck="false">"#));
    assert!(!page.contains(r#"spellcheck="true""#));
}

#[test]
fn both_new_master_password_fields_offer_a_passphrase() {
    let page = include_str!("assets/index.html");
    for field in ["c-master", "p-new"] {
        assert!(
            page.contains(&format!(r#"data-suggest="{field}""#)),
            "{field}"
        );
    }
    assert!(
        page.contains("CC BY 3.0 US"),
        "the word list is not credited"
    );
}
