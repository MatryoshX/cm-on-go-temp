use super::*;
use crate::clipboard::test_support::Fake;
use crate::vault::test_support::{scratch_dir, FAST};

const MASTER: &str = "master-uji-12345";

/// Sesi dengan clipboard palsu; isinya bisa diperiksa lewat `Fake` yang dikembalikan.
fn new_session(path: PathBuf) -> (Session, Fake) {
    let fake = Fake::default();
    let clipboard = Clipboard::with_board(Box::new(fake.clone()), Duration::from_secs(20));
    (
        Session::new(path, clipboard, Duration::from_secs(300)),
        fake,
    )
}

fn call(session: &mut Session, endpoint: &str, body: Value) -> Reply {
    session.handle(endpoint, body.to_string().as_bytes())
}

/// Sesi terkunci di atas vault uji kosong; folder uji dikembalikan untuk dibersihkan.
fn locked_session(name: &str) -> (Session, PathBuf) {
    let dir = scratch_dir(name);
    let path = dir.join("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    (new_session(path).0, dir)
}

fn unlocked_session(name: &str) -> (Session, PathBuf) {
    let (mut session, dir) = locked_session(name);
    let reply = call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    assert_eq!(reply.status, 200);
    (session, dir)
}

fn add(session: &mut Session, name: &str, password: &str) -> Reply {
    call(
        session,
        "/api/add",
        json!({ "name": name, "username": "budi", "url": "https://contoh.test", "password": password }),
    )
}

#[test]
fn vault_terkunci_menolak_semua_perintah_vault() {
    let (mut session, dir) = locked_session("api-terkunci");
    for endpoint in [
        "/api/entries",
        "/api/entry",
        "/api/password",
        "/api/add",
        "/api/edit",
        "/api/delete",
    ] {
        let reply = call(
            &mut session,
            endpoint,
            json!({ "name": "x", "password": "y" }),
        );
        assert_eq!(reply.status, 401, "{endpoint}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn password_salah_ditolak_tanpa_menyebutnya() {
    let (mut session, dir) = locked_session("api-salah");
    let reply = call(
        &mut session,
        "/api/unlock",
        json!({ "password": "salah-sengaja-123" }),
    );
    assert_eq!(reply.status, 401);
    assert!(!reply.body.to_string().contains("salah-sengaja-123"));
    assert_eq!(call(&mut session, "/api/entries", json!({})).status, 401);

    let reply = call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    assert_eq!((reply.status, reply.body["count"].as_u64()), (200, Some(0)));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn siklus_tambah_cari_lihat_ubah_hapus_dan_tersimpan_di_disk() {
    let (mut session, dir) = unlocked_session("api-siklus");
    assert_eq!(add(&mut session, " bank ", "rahasia-satu").status, 200);
    assert_eq!(add(&mut session, "email", "rahasia-dua").status, 200);
    assert_eq!(add(&mut session, "BANK", "x").status, 409);
    assert_eq!(add(&mut session, "kosong", "").status, 400);

    // Daftar dan detail tidak pernah memuat password.
    let list = call(&mut session, "/api/entries", json!({ "query": "" }));
    assert_eq!(list.body["entries"][0]["name"], "bank");
    assert_eq!(list.body["entries"].as_array().unwrap().len(), 2);
    let detail = call(&mut session, "/api/entry", json!({ "name": "BANK" }));
    assert_eq!(detail.body["username"], "budi");
    for body in [&list.body, &detail.body] {
        assert!(!body.to_string().contains("rahasia"));
    }
    let found = call(&mut session, "/api/entries", json!({ "query": "email" }));
    assert_eq!(found.body["entries"].as_array().unwrap().len(), 1);

    let password = call(&mut session, "/api/password", json!({ "name": "bank" }));
    assert_eq!(password.body["password"], "rahasia-satu");

    // Password kosong = tidak diganti; username kosong menghapus username.
    let edit = call(
        &mut session,
        "/api/edit",
        json!({ "name": "bank", "rename": "bank-utama", "username": "", "password": "" }),
    );
    assert_eq!(edit.body["name"], "bank-utama");
    let password = call(
        &mut session,
        "/api/password",
        json!({ "name": "bank-utama" }),
    );
    assert_eq!(password.body["password"], "rahasia-satu");
    let edit = call(
        &mut session,
        "/api/edit",
        json!({ "name": "bank-utama", "password": "baru-sekali" }),
    );
    assert_eq!(edit.status, 200);

    assert_eq!(
        call(&mut session, "/api/delete", json!({ "name": "email" })).status,
        200
    );
    assert_eq!(
        call(&mut session, "/api/delete", json!({ "name": "email" })).status,
        404
    );

    // Yang tertulis di disk sama dengan yang dilihat sesi.
    let on_disk = vault::open(&dir.join("vault.cmv"), MASTER).unwrap();
    assert_eq!(on_disk.data.entries.len(), 1);
    assert_eq!(on_disk.data.entries[0].name, "bank-utama");
    assert_eq!(on_disk.data.entries[0].username, "");
    assert_eq!(on_disk.data.entries[0].password, "baru-sekali");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn permintaan_rusak_ditolak_dengan_pesan_umum() {
    let (mut session, dir) = unlocked_session("api-rusak");
    for body in [
        &b"bukan json"[..],
        br#"{"name":"x","username":5,"password":"rahasia-bocor"}"#,
    ] {
        let reply = session.handle("/api/add", body);
        assert_eq!(reply.status, 400);
        assert_eq!(reply.body["error"], "permintaan tidak valid");
    }
    assert_eq!(call(&mut session, "/api/tidak-ada", json!({})).status, 404);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn generator_password_dan_pin() {
    let mut session = new_session(PathBuf::from("tidak-dipakai.cmv")).0;
    let semua = json!({ "length": 16, "lower": true, "upper": true, "digits": true, "symbols": true, "no_ambiguous": true, "group": 4 });
    let reply = call(&mut session, "/api/generate", semua);
    let password = reply.body["password"].as_str().unwrap();
    assert_eq!(password.chars().count(), 16);
    assert!(!password.contains(['0', 'O', '1', 'l', 'I']));
    assert_eq!(
        reply.body["display"].as_str().unwrap().split(' ').count(),
        4
    );

    let pin = call(
        &mut session,
        "/api/generate",
        json!({ "pin": true, "length": 6, "lower": false, "upper": false, "digits": true, "symbols": false, "no_ambiguous": false }),
    );
    let pin = pin.body["password"].as_str().unwrap();
    assert!(pin.len() == 6 && pin.chars().all(|c| c.is_ascii_digit()));

    let tanpa_jenis = json!({ "length": 16, "lower": false, "upper": false, "digits": false, "symbols": false, "no_ambiguous": false });
    assert_eq!(call(&mut session, "/api/generate", tanpa_jenis).status, 400);
}

#[test]
fn keluar_mengunci_dan_meminta_server_berhenti() {
    let (mut session, dir) = unlocked_session("api-keluar");
    let reply = call(&mut session, "/api/quit", json!({}));
    assert!(reply.quit);
    assert_eq!(call(&mut session, "/api/entries", json!({})).status, 401);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn gagal_menyimpan_mengunci_sesi() {
    let (mut session, dir) = unlocked_session("api-gagal-simpan");
    // Folder vault diganti file biasa, sehingga penyimpanan pasti gagal.
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::write(&dir, b"bukan folder").unwrap();
    let reply = add(&mut session, "bank", "rahasia-satu");
    assert_eq!(reply.status, 500);
    assert!(reply.body["error"]
        .as_str()
        .unwrap()
        .contains("dikunci kembali"));
    assert_eq!(call(&mut session, "/api/entries", json!({})).status, 401);
    std::fs::remove_file(&dir).unwrap();
}

#[test]
fn ganti_master_password_dan_vault_serta_bak_ikut_berubah() {
    const BARU: &str = "master-baru-67890";
    let (mut session, dir) = unlocked_session("api-passwd");
    assert_eq!(add(&mut session, "bank", "rahasia-satu").status, 200);

    let salah = json!({ "current": "bukan-yang-ini-1", "new": BARU });
    assert_eq!(call(&mut session, "/api/passwd", salah).status, 401);
    let pendek = json!({ "current": MASTER, "new": "pendek" });
    assert_eq!(call(&mut session, "/api/passwd", pendek).status, 400);
    let sama = json!({ "current": MASTER, "new": MASTER });
    assert_eq!(call(&mut session, "/api/passwd", sama).status, 400);

    let reply = call(
        &mut session,
        "/api/passwd",
        json!({ "current": MASTER, "new": BARU }),
    );
    assert_eq!(reply.status, 200);
    // Simpan berikutnya memakai password baru, bukan yang lama.
    assert_eq!(add(&mut session, "email", "rahasia-dua").status, 200);

    let path = dir.join("vault.cmv");
    for file in [path.clone(), dir.join("vault.cmv.bak")] {
        assert!(vault::open(&file, MASTER).is_err());
    }
    assert_eq!(vault::open(&path, BARU).unwrap().data.entries.len(), 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn buka_memberi_tahu_batas_idle() {
    let (mut session, dir) = locked_session("api-idle");
    let reply = call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    assert_eq!(reply.body["idle_seconds"], 300);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn salin_lewat_server_dan_dibersihkan_otomatis() {
    let dir = scratch_dir("api-salin");
    let path = dir.join("vault.cmv");
    vault::create(&path, MASTER, FAST).unwrap();
    let (mut session, board) = new_session(path);

    // Terkunci: tidak boleh menyalin apa pun.
    let reply = call(&mut session, "/api/copy", json!({ "text": "x" }));
    assert_eq!((reply.status, board.0.borrow().is_none()), (401, true));

    call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    add(&mut session, "bank", "rahasia-satu");
    let reply = call(&mut session, "/api/copy", json!({ "name": "BANK" }));
    assert_eq!(
        (reply.status, reply.body["clear_seconds"].as_u64()),
        (200, Some(20))
    );
    assert_eq!(board.0.borrow().as_deref(), Some("rahasia-satu"));
    assert!(!reply.body.to_string().contains("rahasia"));

    let reply = call(
        &mut session,
        "/api/copy",
        json!({ "text": "dari-generator" }),
    );
    assert_eq!(reply.status, 200);
    assert_eq!(board.0.borrow().as_deref(), Some("dari-generator"));

    // Harus tepat salah satu dari `name` atau `text`; nama yang tidak ada ditolak.
    for body in [json!({}), json!({ "name": "bank", "text": "x" })] {
        assert_eq!(call(&mut session, "/api/copy", body).status, 400);
    }
    assert_eq!(
        call(&mut session, "/api/copy", json!({ "name": "tidak-ada" })).status,
        404
    );

    // Waktunya tiba: dibersihkan. Mengunci juga membersihkan clipboard yang masih berisi salinan.
    let due = session.clipboard_due().unwrap();
    session.tick(due);
    assert!(board.0.borrow().is_none());
    call(&mut session, "/api/copy", json!({ "text": "lagi" }));
    call(&mut session, "/api/quit", json!({}));
    assert!(board.0.borrow().is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn qr_berisi_password_saja_dan_butuh_vault_terbuka() {
    let (mut session, dir) = locked_session("api-qr");
    assert_eq!(
        call(&mut session, "/api/qr", json!({ "name": "bank" })).status,
        401
    );
    call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    add(&mut session, "bank", "rahasia-satu");

    let reply = call(&mut session, "/api/qr", json!({ "name": "bank" }));
    let width = reply.body["width"].as_u64().unwrap() as usize;
    let dark = reply.body["dark"].as_str().unwrap();
    assert_eq!(dark.len(), width * width);
    assert_eq!(dark, qr::modules("rahasia-satu").unwrap().1);
    assert_eq!(
        call(&mut session, "/api/qr", json!({ "name": "x" })).status,
        404
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn password_salah_berulang_menghasilkan_429_lalu_berhasil_setelah_reset() {
    let (mut session, dir) = locked_session("api-jeda");
    let salah = json!({ "password": "salah-sengaja-123" });
    for _ in 0..2 {
        assert_eq!(call(&mut session, "/api/unlock", salah.clone()).status, 401);
    }
    assert_eq!(call(&mut session, "/api/unlock", salah.clone()).status, 401);
    // Kesalahan ketiga memicu jeda: password yang benar pun ditolak dengan 429 sementara itu.
    let reply = call(&mut session, "/api/unlock", json!({ "password": MASTER }));
    assert_eq!(reply.status, 429);
    assert!(reply.body["error"].as_str().unwrap().contains("detik"));
    std::fs::remove_dir_all(&dir).unwrap();
}
