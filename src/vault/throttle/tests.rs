use super::*;
use crate::vault::test_support::scratch_dir;

#[test]
fn jeda_naik_bertahap_dan_dibatasi() {
    let jeda: Vec<u64> = (0..10).map(delay_secs).collect();
    assert_eq!(jeda, [0, 0, 0, 2, 4, 8, 16, 32, 60, 60]);
    assert_eq!(delay_secs(u64::MAX), 60);
}

#[test]
fn jeda_berlaku_sampai_waktunya_lewat() {
    let dir = scratch_dir("throttle");
    std::fs::create_dir_all(&dir).unwrap();
    let vault = dir.join("vault.cmv");

    assert!(check_delay_at(&vault, 1000).is_ok());
    record_failure_at(&vault, 1000);
    record_failure_at(&vault, 1001);
    assert!(check_delay_at(&vault, 1001).is_ok()); // dua kali salah masih bebas

    record_failure_at(&vault, 1002); // ketiga: jeda 2 detik
    assert!(matches!(
        check_delay_at(&vault, 1003),
        Err(VaultError::TooManyAttempts(1))
    ));
    assert!(check_delay_at(&vault, 1004).is_ok());

    record_failure_at(&vault, 1004); // keempat: jeda 4 detik
    assert!(matches!(
        check_delay_at(&vault, 1004),
        Err(VaultError::TooManyAttempts(4))
    ));

    reset(&vault);
    assert!(check_delay_at(&vault, 1004).is_ok());
    assert!(!state_path(&vault).exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn catatan_rusak_atau_jam_mundur_tidak_mengunci_lama() {
    let dir = scratch_dir("throttle-rusak");
    std::fs::create_dir_all(&dir).unwrap();
    let vault = dir.join("vault.cmv");

    std::fs::write(state_path(&vault), "bukan angka").unwrap();
    assert!(check_delay_at(&vault, 1000).is_ok());

    // Salah terakhir "di masa depan" (jam mundur): jeda tetap paling lama 60 detik.
    std::fs::write(state_path(&vault), "50 9999999999\n").unwrap();
    assert!(matches!(
        check_delay_at(&vault, 1000),
        Err(VaultError::TooManyAttempts(60))
    ));
    std::fs::remove_dir_all(&dir).unwrap();
}
