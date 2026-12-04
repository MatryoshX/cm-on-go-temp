use super::*;
use crate::vault::test_support::scratch_dir;

#[test]
fn delay_grows_gradually_and_is_capped() {
    let delays: Vec<u64> = (0..10).map(delay_secs).collect();
    assert_eq!(delays, [0, 0, 0, 2, 4, 8, 16, 32, 60, 60]);
    assert_eq!(delay_secs(u64::MAX), 60);
}

#[test]
fn delay_applies_until_its_time_has_passed() {
    let dir = scratch_dir("throttle");
    std::fs::create_dir_all(&dir).unwrap();
    let vault = dir.join("vault.cmv");

    assert!(check_delay_at(&vault, 1000).is_ok());
    record_failure_at(&vault, 1000);
    record_failure_at(&vault, 1001);
    assert!(check_delay_at(&vault, 1001).is_ok()); // two failures are still free

    record_failure_at(&vault, 1002); // third: 2 second delay
    assert!(matches!(
        check_delay_at(&vault, 1003),
        Err(VaultError::TooManyAttempts(1))
    ));
    assert!(check_delay_at(&vault, 1004).is_ok());

    record_failure_at(&vault, 1004); // fourth: 4 second delay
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
fn corrupt_record_or_backwards_clock_does_not_lock_for_long() {
    let dir = scratch_dir("throttle-corrupt");
    std::fs::create_dir_all(&dir).unwrap();
    let vault = dir.join("vault.cmv");

    std::fs::write(state_path(&vault), "not a number").unwrap();
    assert!(check_delay_at(&vault, 1000).is_ok());

    // Last failure "in the future" (clock went backwards): the delay is still at most 60 seconds.
    std::fs::write(state_path(&vault), "50 9999999999\n").unwrap();
    assert!(matches!(
        check_delay_at(&vault, 1000),
        Err(VaultError::TooManyAttempts(60))
    ));
    std::fs::remove_dir_all(&dir).unwrap();
}
