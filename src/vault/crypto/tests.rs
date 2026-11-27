use super::*;
use crate::vault::test_support::FAST;

#[test]
fn kunci_bergantung_pada_password_dan_salt() {
    let a = derive_key("satu", &[1; SALT_LEN], &FAST).unwrap();
    assert_eq!(*a, *derive_key("satu", &[1; SALT_LEN], &FAST).unwrap());
    assert_ne!(*a, *derive_key("dua", &[1; SALT_LEN], &FAST).unwrap());
    assert_ne!(*a, *derive_key("satu", &[2; SALT_LEN], &FAST).unwrap());
}

#[test]
fn enkripsi_bolak_balik_dan_aad_wajib_sama() {
    let key = derive_key("pw", &[0; SALT_LEN], &FAST).unwrap();
    let nonce = [5; NONCE_LEN];
    let sealed = encrypt(&key, &nonce, b"header", b"rahasia").unwrap();
    assert_ne!(&sealed[..7], b"rahasia");
    assert_eq!(
        &**decrypt(&key, &nonce, b"header", &sealed).unwrap(),
        b"rahasia"
    );
    assert!(decrypt(&key, &nonce, b"headeR", &sealed).is_err());
}

#[test]
fn kalibrasi_target_sangat_kecil_memakai_iterasi_minimum() {
    let params = calibrate(Duration::from_millis(1)).unwrap();
    assert_eq!(params.iterations, MIN_CALIBRATED_ITERATIONS);
    assert_eq!(params.memory_kib, CALIBRATION_MEMORY_KIB);
    assert!(params.validate().is_ok());
}
