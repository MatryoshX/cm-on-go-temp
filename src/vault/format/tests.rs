use super::*;

fn header() -> Header {
    Header {
        params: KdfParams {
            memory_kib: 64,
            iterations: 3,
            parallelism: 1,
        },
        salt: [7; SALT_LEN],
        nonce: [9; NONCE_LEN],
    }
}

// Header + 16 byte "data" palsu, cukup untuk lolos pemeriksaan panjang.
fn file_with(header: &Header) -> Vec<u8> {
    let mut file = header.to_bytes().to_vec();
    file.extend_from_slice(&[0; TAG_LEN]);
    file
}

#[test]
fn header_bolak_balik() {
    let file = file_with(&header());
    // Tata letak file versi 1 tidak boleh berubah: penanda + versi 1, header 62 byte.
    assert_eq!(file[..AT_MEMORY], *b"CMVAULT\0\x01\0");
    assert_eq!(HEADER_LEN, 62);
    let parsed = Header::parse(&file).unwrap();
    assert_eq!(parsed.params.memory_kib, 64);
    assert_eq!(parsed.params.iterations, 3);
    assert_eq!(parsed.params.parallelism, 1);
    assert_eq!(parsed.salt, [7; SALT_LEN]);
    assert_eq!(parsed.nonce, [9; NONCE_LEN]);
}

#[test]
fn penanda_salah_dan_file_pendek_ditolak() {
    let mut file = file_with(&header());
    file[0] = b'X';
    assert!(matches!(
        Header::parse(&file),
        Err(VaultError::InvalidFormat(_))
    ));
    assert!(Header::parse(b"").is_err());
    let file = file_with(&header());
    assert!(Header::parse(&file[..HEADER_LEN]).is_err());
}

#[test]
fn versi_tidak_dikenal_ditolak() {
    let mut file = file_with(&header());
    file[AT_VERSION] = 2;
    assert!(matches!(
        Header::parse(&file),
        Err(VaultError::UnsupportedVersion(2))
    ));
}

#[test]
fn parameter_di_luar_batas_ditolak() {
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
        assert!(Header::parse(&file_with(&bad)).is_err());
    }
}
