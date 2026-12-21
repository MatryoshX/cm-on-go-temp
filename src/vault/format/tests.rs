use super::*;

fn header() -> Header {
    Header {
        params: KdfParams {
            memory_kib: 64,
            iterations: 3,
            parallelism: 1,
        },
        salt: [7; SALT_LEN],
        wrap_nonce: [8; NONCE_LEN],
        wrapped_key: [6; WRAPPED_KEY_LEN],
        data_nonce: [9; NONCE_LEN],
    }
}

// Header + 16 bytes of fake "data", enough to pass the length check.
fn file_with(header: &Header) -> Vec<u8> {
    let mut file = header.to_bytes().to_vec();
    file.extend_from_slice(&[0; TAG_LEN]);
    file
}

fn current(file: &[u8]) -> Header {
    match parse(file) {
        Ok(Parsed::Current(header)) => header,
        _ => panic!("expected a current header"),
    }
}

#[test]
fn header_round_trip() {
    let file = file_with(&header());
    // The file layout is the same as in version 2: marker + version 4, 134-byte header.
    assert_eq!(file[..AT_MEMORY], *b"CMVAULT\0\x04\0");
    assert_eq!(HEADER_LEN, 134);
    let parsed = current(&file);
    assert_eq!(parsed.params.memory_kib, 64);
    assert_eq!(parsed.params.iterations, 3);
    assert_eq!(parsed.params.parallelism, 1);
    assert_eq!(parsed.salt, [7; SALT_LEN]);
    assert_eq!(parsed.wrap_nonce, [8; NONCE_LEN]);
    assert_eq!(parsed.wrapped_key, [6; WRAPPED_KEY_LEN]);
    assert_eq!(parsed.data_nonce, [9; NONCE_LEN]);
}

#[test]
fn wrap_aad_is_the_start_of_the_header() {
    let h = header();
    let aad = Header::wrap_aad(VERSION, &h.params, &h.salt, &h.wrap_nonce);
    assert_eq!(aad[..], h.to_bytes()[..AT_WRAPPED_KEY]);
}

#[test]
fn version_1_header_is_recognized() {
    // Same first 62 bytes as the later versions, then straight to the data.
    let mut file = file_with(&header())[..LEGACY_HEADER_LEN + TAG_LEN].to_vec();
    file[AT_VERSION] = 1;
    let Ok(Parsed::Legacy(legacy)) = parse(&file) else {
        panic!("expected a version 1 header");
    };
    assert_eq!(legacy.salt, [7; SALT_LEN]);
    assert_eq!(legacy.nonce, [8; NONCE_LEN]);
    assert_eq!(older_version(&file), Some(1));
    assert_eq!(older_version(&file_with(&header())), None);
}

#[test]
fn version_2_has_the_same_layout_and_is_told_apart() {
    let mut file = file_with(&header());
    file[AT_VERSION] = 2;
    let Ok(Parsed::Previous(2, previous)) = parse(&file) else {
        panic!("expected a version 2 header");
    };
    assert_eq!(previous.wrapped_key, [6; WRAPPED_KEY_LEN]);
    assert_eq!(older_version(&file), Some(2));
    // What the wrapped key authenticates includes the version, so the two differ.
    let h = header();
    assert_ne!(
        Header::wrap_aad(2, &h.params, &h.salt, &h.wrap_nonce),
        Header::wrap_aad(VERSION, &h.params, &h.salt, &h.wrap_nonce)
    );
}

#[test]
fn wrong_marker_and_short_file_are_rejected() {
    let mut file = file_with(&header());
    file[0] = b'X';
    assert!(matches!(parse(&file), Err(VaultError::InvalidFormat(_))));
    assert!(parse(b"").is_err());
    assert!(parse(&MAGIC[..]).is_err());
    let file = file_with(&header());
    assert!(parse(&file[..HEADER_LEN]).is_err());
}

#[test]
fn unknown_version_is_rejected() {
    for version in [0, 5] {
        let mut file = file_with(&header());
        file[AT_VERSION] = version;
        assert!(matches!(
            parse(&file),
            Err(VaultError::UnsupportedVersion(v)) if v == u16::from(version)
        ));
    }
}

#[test]
fn parameters_out_of_range_are_rejected() {
    for (memory_kib, iterations, parallelism) in [
        (MAX_MEMORY_KIB + 1, 3, 1),
        (64, 0, 1),
        (64, MAX_ITERATIONS + 1, 1),
        (64, 3, 0),
        (64, 3, MAX_PARALLELISM + 1),
        (7, 3, 1),
    ] {
        let mut bad = header();
        bad.params = KdfParams {
            memory_kib,
            iterations,
            parallelism,
        };
        assert!(parse(&file_with(&bad)).is_err());
    }
}
