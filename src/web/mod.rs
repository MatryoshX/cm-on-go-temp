// The web module: the local HTTP server for `cm ui` (CP5).
//
// - Listens only on 127.0.0.1 on a random port; one request is served at a time (no extra
//   threads, no async), so no shared state is needed.
// - The page (HTML/CSS/JS) is embedded in cm.exe through `include_str!`; there are no external
//   sources.
// - Every API call must pass `Guard` (Host, Origin, token) and is then forwarded to `api`, which calls the application
//   layer (`app::Session`, CP29).
// - CP9: the window itself is opened by `shell`. Only one server can use a vault at a time
//   (`InstanceLock`).
// - CP9.1: the page tells the server when its window is closing (`/api/closed`); the server
//   stops shortly after unless the page calls again, as it does after a reload (see `schedule`).
// - CP10: the page's fonts are embedded as well (`/fonts/...`), so it still loads nothing from
//   outside.
// - CP11: so are the service icons (`/icons.json`).
// - CP13.1: `/api/backup` and `/api/restore` carry a backup file as base64 inside JSON; the page
//   saves and opens the file with the browser's own file dialogs.
// - CP13.2: `/api/install` copies the program to a drive the person names (see install.rs).
// - CP14: the page's icon (`/favicon.svg`) is embedded too; the CSP gained `img-src 'self'` for it
//   (ROADMAP-V3, section 9).
//
// Rust concepts that appear here: `include_str!` (inserts a file's contents at compile time),
// iterators (`incoming_requests`), `Option`/`let ... else` for early rejection, and `&mut` for
// lending the session to the request handler.

mod api;
mod guard;
mod schedule;

use crate::app::Session;
use crate::clipboard::Clipboard;
use crate::instance_lock::InstanceLock;
use crate::shell;
use guard::{Denied, Guard, TOKEN_HEADER};
use schedule::Schedule;
use serde_json::json;
use std::io::{Cursor, Read};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};
use zeroize::Zeroizing;

const MAX_BODY_BYTES: usize = 64 * 1024;
/// A restore carries a whole backup file, so it is allowed to be larger.
const MAX_RESTORE_BODY_BYTES: usize = 8 * 1024 * 1024;
const JSON: &str = "application/json";

/// The page's notice that its window is closing. It is answered before the session sees it and
/// never counts as activity.
const CLOSED_PATH: &str = "/api/closed";

/// Files served without a token (their content is not secret): address, content type, content.
type Asset = (&'static str, &'static str, &'static [u8]);

const HTML: &str = "text/html; charset=utf-8";
const FONT: &str = "font/woff2";
const SVG: &str = "image/svg+xml";

const ASSETS: [Asset; 18] = [
    ("/", HTML, include_bytes!("assets/index.html")),
    (
        "/app.js",
        "text/javascript; charset=utf-8",
        include_bytes!("assets/app.js"),
    ),
    (
        "/style.css",
        "text/css; charset=utf-8",
        include_bytes!("assets/style.css"),
    ),
    ("/icons.json", JSON, include_bytes!("assets/icons.json")),
    ("/favicon.svg", SVG, include_bytes!("assets/favicon.svg")),
    (
        "/fonts/OFL.txt",
        "text/plain; charset=utf-8",
        include_bytes!("assets/fonts/OFL.txt"),
    ),
    (
        "/fonts/jp-latin.woff2",
        FONT,
        include_bytes!("assets/fonts/jp-latin.woff2"),
    ),
    (
        "/fonts/jp-latin-ext.woff2",
        FONT,
        include_bytes!("assets/fonts/jp-latin-ext.woff2"),
    ),
    (
        "/fonts/jp-kana-a.woff2",
        FONT,
        include_bytes!("assets/fonts/jp-kana-a.woff2"),
    ),
    (
        "/fonts/jp-kana-b.woff2",
        FONT,
        include_bytes!("assets/fonts/jp-kana-b.woff2"),
    ),
    (
        "/fonts/jp-kana-mu.woff2",
        FONT,
        include_bytes!("assets/fonts/jp-kana-mu.woff2"),
    ),
    (
        "/fonts/jp-kana-wi.woff2",
        FONT,
        include_bytes!("assets/fonts/jp-kana-wi.woff2"),
    ),
    (
        "/fonts/jp-kana-mo.woff2",
        FONT,
        include_bytes!("assets/fonts/jp-kana-mo.woff2"),
    ),
    (
        "/fonts/jp-kana-ka.woff2",
        FONT,
        include_bytes!("assets/fonts/jp-kana-ka.woff2"),
    ),
    (
        "/fonts/jp-kana-ke.woff2",
        FONT,
        include_bytes!("assets/fonts/jp-kana-ke.woff2"),
    ),
    (
        "/fonts/jp-punctuation.woff2",
        FONT,
        include_bytes!("assets/fonts/jp-punctuation.woff2"),
    ),
    (
        "/fonts/jp-kanji.woff2",
        FONT,
        include_bytes!("assets/fonts/jp-kanji.woff2"),
    ),
    (
        "/fonts/mono-latin.woff2",
        FONT,
        include_bytes!("assets/fonts/mono-latin.woff2"),
    ),
];

/// Sent with every response. The CSP only allows scripts, styles, fonts, images, and connections
/// from this server, so the page cannot load or contact anything outside this computer.
const SECURITY_HEADERS: [(&str, &str); 4] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; \
         img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
    ),
    ("Cache-Control", "no-store"),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
];

/// Settings for `cm ui`.
pub struct Options {
    pub open_browser: bool,
    /// Open the window with a temporary, empty browser profile.
    pub clean_profile: bool,
    /// With no authorized API call for this long, the vault is locked and the server stops.
    pub idle: Duration,
    /// How long before a copied password is cleared from the clipboard.
    pub clear_after: Duration,
}

struct Answer {
    status: u16,
    content_type: &'static str,
    body: Vec<u8>,
    quit: bool,
    /// An API request with the right token; only this postpones the idle lock.
    active: bool,
    /// The page announced that its window is closing.
    closing: bool,
}

impl Answer {
    fn error(status: u16, message: &str) -> Self {
        Self {
            status,
            content_type: JSON,
            body: json!({ "error": message }).to_string().into_bytes(),
            quit: false,
            active: false,
            closing: false,
        }
    }

    fn closing_notice() -> Self {
        Self {
            status: 200,
            content_type: JSON,
            body: json!({}).to_string().into_bytes(),
            quit: false,
            active: false,
            closing: true,
        }
    }
}

/// Runs the server until the user presses "Lock and quit", the window is closed, or the idle
/// time runs out. The vault does not have to exist yet: the page offers to create it.
pub fn serve(vault_path: PathBuf, options: &Options) -> Result<(), String> {
    // Held until the server stops, so no other cm saves to this vault in the meantime.
    let _lock = InstanceLock::acquire(&vault_path)?;
    let server =
        Server::http("127.0.0.1:0").map_err(|e| format!("could not start the server: {e}"))?;
    let port = server
        .server_addr()
        .to_ip()
        .map(|addr| addr.port())
        .ok_or("the server is not using an IP address")?;
    let guard = Guard::new(port);
    let mut session = Session::new(
        vault_path,
        Clipboard::system(options.clear_after),
        options.idle,
    );

    println!("UI server running at http://127.0.0.1:{port}/ (from this computer only).");
    // The address contains the session token; it is only printed if no window was opened.
    let window = if options.open_browser {
        shell::open(&guard.start_url(), options.clean_profile)
    } else {
        None
    };
    if let Some(window) = &window {
        println!("Window opened.");
        if options.clean_profile && !window.is_clean() {
            println!("No Brave or Edge was found: the page opened in your default browser, with its extensions.");
        }
    } else {
        println!("Open this address in a browser:\n  {}", guard.start_url());
    }
    println!("Stop it with the \"Lock and quit\" button on the page (or Ctrl+C).");
    println!(
        "Closing the window also stops it (after about {} seconds).",
        schedule::CLOSE_GRACE.as_secs()
    );
    println!(
        "Locks and stops automatically after {} minute(s) without activity.",
        options.idle.as_secs() / 60
    );

    // One thread: `recv_timeout` waits for a request at most until the next scheduled event
    // (the clipboard must be cleared, the idle time runs out, or the page's grace period after a closing notice ends).
    let mut schedule = Schedule::new(options.idle, Instant::now());
    loop {
        let now = Instant::now();
        session.tick(now);
        print_notices(&mut session);
        if let Some(reason) = schedule.stop_reason(now) {
            println!("{reason}");
            break;
        }
        let wait = schedule
            .wake_at(session.clipboard_due())
            .saturating_duration_since(now);
        let request = server
            .recv_timeout(wait)
            .map_err(|e| format!("the server stopped unexpectedly: {e}"))?;
        if let Some(request) = request {
            let outcome = respond(&guard, &mut session, request);
            print_notices(&mut session);
            let now = Instant::now();
            if outcome.active {
                schedule.note_activity(now);
            }
            if outcome.closing {
                schedule.note_closing(now);
            }
            if outcome.quit {
                println!("Vault locked and server stopped.");
                break;
            }
        }
    }
    session.lock();
    print_notices(&mut session);
    Ok(())
}

/// The server runs in the user's terminal; the page has no place for these warnings.
fn print_notices(session: &mut Session) {
    for notice in session.take_notices() {
        eprintln!("{notice}");
    }
}

/// What the server loop needs to know after one request has been answered.
struct Outcome {
    quit: bool,
    active: bool,
    closing: bool,
}

/// Answers one request.
fn respond(guard: &Guard, session: &mut Session, mut request: Request) -> Outcome {
    let answer = answer(guard, session, &mut request);
    let mut headers: Vec<Header> = SECURITY_HEADERS
        .iter()
        .map(|&(name, value)| header(name, value))
        .collect();
    headers.push(header("Content-Type", answer.content_type));
    let body = answer.body;
    let length = body.len();
    let response = Response::new(
        StatusCode(answer.status),
        headers,
        Cursor::new(body),
        Some(length),
        None,
    );
    // A client that already closed the connection is not a problem for the server.
    let _ = request.respond(response);
    Outcome {
        quit: answer.quit,
        active: answer.active,
        closing: answer.closing,
    }
}

fn answer(guard: &Guard, session: &mut Session, request: &mut Request) -> Answer {
    let method = request.method().clone();
    let path = request.url().to_string();
    if let Err(denied) = guard.check_origin(
        header_value(request, "Host"),
        header_value(request, "Origin"),
    ) {
        return denied_answer(&denied);
    }

    if method == Method::Get {
        return ASSETS
            .iter()
            .find(|(asset_path, _, _)| *asset_path == path)
            .map_or_else(
                || Answer::error(404, "not found"),
                |&(_, content_type, body)| Answer {
                    status: 200,
                    content_type,
                    body: body.to_vec(),
                    quit: false,
                    active: false,
                    closing: false,
                },
            );
    }
    if method != Method::Post || !path.starts_with("/api/") {
        return Answer::error(404, "not found");
    }

    if let Err(denied) = guard.check_token(header_value(request, TOKEN_HEADER)) {
        return denied_answer(&denied);
    }
    if path == CLOSED_PATH {
        return Answer::closing_notice();
    }
    let Some(body) = read_body(request, body_limit(&path)) else {
        return Answer::error(413, "request too large");
    };
    let reply = api::handle(session, &path, &body);
    Answer {
        status: reply.status,
        content_type: JSON,
        body: reply.body.to_string().into_bytes(),
        quit: reply.quit,
        active: true,
        closing: false,
    }
}

/// The rejection message is deliberately generic: it does not say which part was wrong.
fn denied_answer(denied: &Denied) -> Answer {
    match denied {
        Denied::Host | Denied::Origin => Answer::error(403, "denied"),
        Denied::Token => Answer::error(401, "invalid token"),
    }
}

fn body_limit(path: &str) -> usize {
    if path == "/api/restore" {
        MAX_RESTORE_BODY_BYTES
    } else {
        MAX_BODY_BYTES
    }
}

/// Reads the request body with a size limit. The buffer is allocated once so it never moves in
/// memory, then overwritten with zeros when dropped (the body can contain a password).
fn read_body(request: &mut Request, limit: usize) -> Option<Zeroizing<Vec<u8>>> {
    let mut body = Zeroizing::new(Vec::with_capacity(limit + 1));
    request
        .as_reader()
        .take(limit as u64 + 1)
        .read_to_end(&mut body)
        .ok()?;
    (body.len() <= limit).then_some(body)
}

fn header_value<'a>(request: &'a Request, name: &'static str) -> Option<&'a str> {
    request
        .headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str())
}

/// Only called with fixed text from this program (see the test), so it cannot fail.
fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).expect("fixed headers must be valid")
}

#[cfg(test)]
mod tests;
