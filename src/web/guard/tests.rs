use super::*;

fn guard() -> Guard {
    Guard::new(8080)
}

#[test]
fn host_must_be_this_servers_loopback_address() {
    let g = guard();
    assert!(g.check_origin(Some("127.0.0.1:8080"), None).is_ok());
    assert!(g.check_origin(Some("localhost:8080"), None).is_ok());
    assert!(g.check_origin(Some("LocalHost:8080"), None).is_ok());
    for wrong in [
        None,
        Some("evil.example"),
        Some("evil.example:8080"),
        Some("127.0.0.1"),
        Some("127.0.0.1:9999"),
        Some("127.0.0.1:8080.evil.example"),
        Some("[::1]:8080"),
    ] {
        assert_eq!(g.check_origin(wrong, None), Err(Denied::Host), "{wrong:?}");
    }
}

#[test]
fn origin_when_present_must_match_host() {
    let g = guard();
    let host = Some("127.0.0.1:8080");
    assert!(g.check_origin(host, Some("http://127.0.0.1:8080")).is_ok());
    for wrong in [
        "null",
        "http://evil.example",
        "https://127.0.0.1:8080",
        "http://127.0.0.1:9999",
        "http://localhost:8080", // differs from the Host that was sent
    ] {
        assert_eq!(g.check_origin(host, Some(wrong)), Err(Denied::Origin));
    }
}

#[test]
fn token_must_be_exact() {
    let g = guard();
    let correct = g.token.clone();
    assert!(g.check_token(Some(&correct)).is_ok());
    assert_eq!(g.check_token(None), Err(Denied::Token));
    assert_eq!(g.check_token(Some("")), Err(Denied::Token));
    assert_eq!(g.check_token(Some(&correct[1..])), Err(Denied::Token));
    let mut wrong = correct.into_bytes();
    wrong[10] ^= 1;
    assert_eq!(
        g.check_token(Some(&String::from_utf8(wrong).unwrap())),
        Err(Denied::Token)
    );
}

#[test]
fn token_is_random_64_hex_and_differs_per_session() {
    let (a, b) = (guard(), guard());
    assert_eq!(a.token.len(), TOKEN_BYTES * 2);
    assert!(a.token.bytes().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(a.token, b.token);
}

#[test]
fn start_address_carries_the_token_in_the_fragment() {
    let g = guard();
    assert_eq!(g.start_url(), format!("http://127.0.0.1:8080/#{}", g.token));
}
