// Modul web: server HTTP lokal untuk `cm ui` (CP5).
//
// - Hanya mendengarkan 127.0.0.1 pada port acak; satu permintaan dilayani pada satu waktu
//   (tanpa thread tambahan, tanpa async), jadi tidak perlu state bersama.
// - Halaman (HTML/CSS/JS) di-embed di cm.exe lewat `include_str!`; tidak ada sumber eksternal.
// - Semua panggilan API wajib lolos `Guard` (Host, Origin, token) lalu diteruskan ke `Session`.
//
// Konsep Rust yang muncul di sini: `include_str!` (menyisipkan isi file saat kompilasi),
// iterator (`incoming_requests`), `Option`/`let ... else` untuk penolakan dini, dan `&mut`
// untuk meminjamkan sesi ke pemroses permintaan.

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

/// Halaman yang disajikan tanpa token (isinya tidak rahasia): alamat, jenis isi, isi.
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

/// Dikirim pada setiap jawaban. CSP hanya mengizinkan skrip, gaya, dan koneksi dari server ini,
/// sehingga halaman tidak bisa memuat atau menghubungi apa pun di luar komputer ini.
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

/// Pengaturan `cm ui`.
pub struct Options {
    pub open_browser: bool,
    /// Tanpa panggilan API berizin selama ini, vault dikunci dan server berhenti.
    pub idle: Duration,
    /// Lama sebelum password yang disalin dibersihkan dari clipboard.
    pub clear_after: Duration,
}

struct Answer {
    status: u16,
    content_type: &'static str,
    body: String,
    quit: bool,
    /// Permintaan API dengan token yang benar; hanya ini yang menunda penguncian idle.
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

/// Menjalankan server sampai pengguna menekan "Kunci dan keluar" atau waktu idle habis.
pub fn serve(vault_path: PathBuf, options: &Options) -> Result<(), String> {
    let server = Server::http("127.0.0.1:0").map_err(|e| format!("gagal memulai server: {e}"))?;
    let port = server
        .server_addr()
        .to_ip()
        .map(|addr| addr.port())
        .ok_or("server tidak memakai alamat IP")?;
    let guard = Guard::new(port);
    let mut session = Session::new(
        vault_path,
        Clipboard::system(options.clear_after),
        options.idle,
    );

    println!("Server UI berjalan di http://127.0.0.1:{port}/ (hanya dari komputer ini).");
    // Alamat berisi token sesi; hanya dicetak bila browser tidak dibuka otomatis.
    if options.open_browser && launch_browser(&guard.start_url()) {
        println!("Browser dibuka.");
    } else {
        println!("Buka alamat ini di browser:\n  {}", guard.start_url());
    }
    println!("Tutup dengan tombol \"Kunci dan keluar\" di halaman (atau Ctrl+C).");
    println!(
        "Otomatis dikunci dan dihentikan setelah {} menit tanpa aktivitas.",
        options.idle.as_secs() / 60
    );

    // Satu thread: `recv_timeout` menunggu permintaan paling lama sampai kejadian terjadwal
    // berikutnya (clipboard harus dibersihkan, atau waktu idle habis).
    let mut last_activity = Instant::now();
    loop {
        let now = Instant::now();
        session.tick(now);
        let idle_deadline = last_activity + options.idle;
        if now >= idle_deadline {
            println!("Tidak ada aktivitas: vault dikunci dan server dihentikan.");
            break;
        }
        let wake = session
            .clipboard_due()
            .map_or(idle_deadline, |due| due.min(idle_deadline));
        let request = server
            .recv_timeout(wake.saturating_duration_since(now))
            .map_err(|e| format!("server berhenti tak terduga: {e}"))?;
        if let Some(request) = request {
            let outcome = respond(&guard, &mut session, request);
            if outcome.active {
                last_activity = Instant::now();
            }
            if outcome.quit {
                println!("Vault dikunci dan server dihentikan.");
                break;
            }
        }
    }
    session.lock();
    Ok(())
}

/// Membuka alamat di browser bawaan Windows. `rundll32` menerima alamat sebagai argumen
/// (tanpa lewat shell), jadi tidak butuh pustaka tambahan dan tidak ada risiko injeksi perintah.
fn launch_browser(url: &str) -> bool {
    cfg!(windows)
        && Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .is_ok()
}

/// Yang perlu diketahui loop server setelah satu permintaan dijawab.
struct Outcome {
    quit: bool,
    active: bool,
}

/// Menjawab satu permintaan.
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
    // Klien yang sudah menutup koneksi bukan masalah bagi server.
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
                || Answer::error(404, "tidak ditemukan"),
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
        return Answer::error(404, "tidak ditemukan");
    }

    if let Err(denied) = guard.check_token(header_value(request, TOKEN_HEADER)) {
        return denied_answer(&denied);
    }
    let Some(body) = read_body(request) else {
        return Answer::error(413, "permintaan terlalu besar");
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

/// Pesan penolakan sengaja umum: tidak menjelaskan bagian mana yang salah.
fn denied_answer(denied: &Denied) -> Answer {
    match denied {
        Denied::Host | Denied::Origin => Answer::error(403, "ditolak"),
        Denied::Token => Answer::error(401, "token tidak valid"),
    }
}

/// Membaca badan permintaan dengan batas ukuran. Penampungnya dialokasikan sekali supaya tidak
/// pernah pindah tempat di memori, lalu ditimpa nol saat dibuang (badan bisa berisi password).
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

/// Hanya dipanggil dengan teks tetap dari program ini (lihat tes), jadi tidak bisa gagal.
fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).expect("header tetap harus valid")
}

#[cfg(test)]
mod tests;
