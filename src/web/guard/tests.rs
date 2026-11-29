use super::*;

fn guard() -> Guard {
    Guard::new(8080)
}

#[test]
fn host_harus_alamat_loopback_server_ini() {
    let g = guard();
    assert!(g.check_origin(Some("127.0.0.1:8080"), None).is_ok());
    assert!(g.check_origin(Some("localhost:8080"), None).is_ok());
    assert!(g.check_origin(Some("LocalHost:8080"), None).is_ok());
    for salah in [
        None,
        Some("evil.example"),
        Some("evil.example:8080"),
        Some("127.0.0.1"),
        Some("127.0.0.1:9999"),
        Some("127.0.0.1:8080.evil.example"),
        Some("[::1]:8080"),
    ] {
        assert_eq!(g.check_origin(salah, None), Err(Denied::Host), "{salah:?}");
    }
}

#[test]
fn origin_bila_ada_harus_sama_dengan_host() {
    let g = guard();
    let host = Some("127.0.0.1:8080");
    assert!(g.check_origin(host, Some("http://127.0.0.1:8080")).is_ok());
    for salah in [
        "null",
        "http://evil.example",
        "https://127.0.0.1:8080",
        "http://127.0.0.1:9999",
        "http://localhost:8080", // beda dengan Host yang dikirim
    ] {
        assert_eq!(g.check_origin(host, Some(salah)), Err(Denied::Origin));
    }
}

#[test]
fn token_harus_tepat() {
    let g = guard();
    let benar = g.token.clone();
    assert!(g.check_token(Some(&benar)).is_ok());
    assert_eq!(g.check_token(None), Err(Denied::Token));
    assert_eq!(g.check_token(Some("")), Err(Denied::Token));
    assert_eq!(g.check_token(Some(&benar[1..])), Err(Denied::Token));
    let mut salah = benar.into_bytes();
    salah[10] ^= 1;
    assert_eq!(
        g.check_token(Some(&String::from_utf8(salah).unwrap())),
        Err(Denied::Token)
    );
}

#[test]
fn token_acak_64_hex_dan_beda_tiap_sesi() {
    let (a, b) = (guard(), guard());
    assert_eq!(a.token.len(), TOKEN_BYTES * 2);
    assert!(a.token.bytes().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(a.token, b.token);
}

#[test]
fn alamat_awal_memuat_token_di_fragmen() {
    let g = guard();
    assert_eq!(g.start_url(), format!("http://127.0.0.1:8080/#{}", g.token));
}
