use super::*;
use crate::vault::test_support::FAST;

#[test]
fn key_depends_on_password_and_salt() {
    let a = derive_key("one", &[1; SALT_LEN], &FAST).unwrap();
    assert_eq!(*a, *derive_key("one", &[1; SALT_LEN], &FAST).unwrap());
    assert_ne!(*a, *derive_key("two", &[1; SALT_LEN], &FAST).unwrap());
    assert_ne!(*a, *derive_key("one", &[2; SALT_LEN], &FAST).unwrap());
}

#[test]
fn encryption_round_trip_and_aad_must_match() {
    let key = derive_key("pw", &[0; SALT_LEN], &FAST).unwrap();
    let nonce = [5; NONCE_LEN];
    let sealed = encrypt(&key, &nonce, b"header", b"secret").unwrap();
    assert_ne!(&sealed[..6], b"secret");
    assert_eq!(
        &**decrypt(&key, &nonce, b"header", &sealed).unwrap(),
        b"secret"
    );
    assert!(decrypt(&key, &nonce, b"headeR", &sealed).is_err());
}

#[test]
fn very_small_calibration_target_uses_minimum_iterations() {
    let params = calibrate(Duration::from_millis(1)).unwrap();
    assert_eq!(params.iterations, MIN_CALIBRATED_ITERATIONS);
    assert_eq!(params.memory_kib, CALIBRATION_MEMORY_KIB);
    assert!(params.validate().is_ok());
}
