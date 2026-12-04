// The web module: the local HTTP server for `cm ui` (CP5).
//
// - Listens only on 127.0.0.1 on a random port; one request is served at a time (no extra
//   threads, no async), so no shared state is needed.
// - The page (HTML/CSS/JS) is embedded in cm.exe through `include_str!`; there are no external
//   sources.
// - Every API call must pass `Guard` (Host, Origin, token) and is then forwarded to `Session`.
//
// Rust concepts that appear here: `include_str!` (inserts a file's contents at compile time),
// iterators (`incoming_requests`), `Option`/`let ... else` for early rejection, and `&mut` for
// lending the session to the request handler.

mod api;
mod guard;

use crate::clipboard::Clipboard;
use api::Session;
use guard::{Denied, Guard, TOKEN_HEADER};
use serde_json::json;
use std::io::{Cursor, Read};
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};
use zeroize::Zeroizing;

const MAX_BODY_BYTES: usize = 64 * 1024;
const JSON: &str = "application/json";

/// Pages served without a token (their content is not secret): address, content type, content.
const ASSETS: [(&str, &str, &str); 3] = [
    (
        "/",
        "text/html; charset=utf-8",
        include_str!("assets/index.html"),
    ),
    (
        "/app.js",
        "text/javascript; charset=utf-8",
        include_str!("assets/app.js"),
    ),
    (
        "/style.css",
        "text/css; charset=utf-8",
        include_str!("assets/style.css"),
    ),
];

/// Sent with every response. The CSP only allows scripts, styles, and connections from this
/// server, so the page cannot load or contact anything outside this computer.
const SECURITY_HEADERS: [(&str, &str); 4] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; \
         base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
    ),
    ("Cache-Control", "no-store"),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
];

/// Settings for `cm ui`.
pub struct Options {
    pub open_browser: bool,
    /// With no authorized API call for this long, the vault is locked and the server stops.
    pub idle: Duration,
    /// How long before a copied password is cleared from the clipboard.
    pub clear_after: Duration,
}

struct Answer {
    status: u16,
    content_type: &'static str,
    body: String,
    quit: bool,
    /// An API request with the right token; only this postpones the idle lock.
    active: bool,
}

impl Answer {
    fn error(status: u16, message: &str) -> Self {
        Self {
            status,
            content_type: JSON,
            body: json!({ "error": message }).to_string(),
            quit: false,
            active: false,
        }
    }
}

/// Runs the server until the user presses "Lock and quit" or the idle time runs out.
pub fn serve(vault_path: PathBuf, options: &Options) -> Result<(), String> {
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
    // The address contains the session token; it is only printed if the browser is not opened
    // automatically.
    if options.open_browser && launch_browser(&guard.start_url()) {
        println!("Browser opened.");
    } else {
        println!("Open this address in a browser:\n  {}", guard.start_url());
    }
    println!("Stop it with the \"Lock and quit\" button on the page (or Ctrl+C).");
    println!(
        "Locks and stops automatically after {} minute(s) without activity.",
        options.idle.as_secs() / 60
    );

    // One thread: `recv_timeout` waits for a request at most until the next scheduled event
    // (the clipboard must be cleared, or the idle time runs out).
    let mut last_activity = Instant::now();
    loop {
        let now = Instant::now();
        session.tick(now);
        let idle_deadline = last_activity + options.idle;
        if now >= idle_deadline {
            println!("No activity: vault locked and server stopped.");
            break;
        }
        let wake = session
            .clipboard_due()
            .map_or(idle_deadline, |due| due.min(idle_deadline));
        let request = server
            .recv_timeout(wake.saturating_duration_since(now))
            .map_err(|e| format!("the server stopped unexpectedly: {e}"))?;
        if let Some(request) = request {
            let outcome = respond(&guard, &mut session, request);
            if outcome.active {
                last_activity = Instant::now();
            }
            if outcome.quit {
                println!("Vault locked and server stopped.");
                break;
            }
        }
    }
    session.lock();
    Ok(())
}

/// Opens the address in the default Windows browser. `rundll32` takes the address as an
/// argument (not through a shell), so it needs no extra library and has no command injection
/// risk.
fn launch_browser(url: &str) -> bool {
    cfg!(windows)
        && Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .is_ok()
}

/// What the server loop needs to know after one request has been answered.
struct Outcome {
    quit: bool,
    active: bool,
}

/// Answers one request.
fn respond(guard: &Guard, session: &mut Session, mut request: Request) -> Outcome {
    let answer = answer(guard, session, &mut request);
    let mut headers: Vec<Header> = SECURITY_HEADERS
        .iter()
        .map(|&(name, value)| header(name, value))
        .collect();
    headers.push(header("Content-Type", answer.content_type));
    let body = answer.body.into_bytes();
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
                    body: body.to_string(),
                    quit: false,
                    active: false,
                },
            );
    }
    if method != Method::Post || !path.starts_with("/api/") {
        return Answer::error(404, "not found");
    }

    if let Err(denied) = guard.check_token(header_value(request, TOKEN_HEADER)) {
        return denied_answer(&denied);
    }
    let Some(body) = read_body(request) else {
        return Answer::error(413, "request too large");
    };
    let reply = session.handle(&path, &body);
    Answer {
        status: reply.status,
        content_type: JSON,
        body: reply.body.to_string(),
        quit: reply.quit,
        active: true,
    }
}

/// The rejection message is deliberately generic: it does not say which part was wrong.
fn denied_answer(denied: &Denied) -> Answer {
    match denied {
        Denied::Host | Denied::Origin => Answer::error(403, "denied"),
        Denied::Token => Answer::error(401, "invalid token"),
    }
}

/// Reads the request body with a size limit. The buffer is allocated once so it never moves in
/// memory, then overwritten with zeros when dropped (the body can contain a password).
fn read_body(request: &mut Request) -> Option<Zeroizing<Vec<u8>>> {
    let mut body = Zeroizing::new(Vec::with_capacity(MAX_BODY_BYTES + 1));
    request
        .as_reader()
        .take(MAX_BODY_BYTES as u64 + 1)
        .read_to_end(&mut body)
        .ok()?;
    (body.len() <= MAX_BODY_BYTES).then_some(body)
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
