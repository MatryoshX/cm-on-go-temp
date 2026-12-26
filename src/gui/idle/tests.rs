use super::*;

const LIMIT: Duration = Duration::from_secs(300);

#[test]
fn expires_exactly_at_the_limit() {
    let start = Instant::now();
    let idle = IdleLock::new(LIMIT, start);
    assert!(!idle.expired(start + LIMIT - Duration::from_millis(1)));
    assert!(idle.expired(start + LIMIT));
}

#[test]
fn input_postpones_the_lock() {
    let start = Instant::now();
    let mut idle = IdleLock::new(LIMIT, start);
    let later = start + Duration::from_secs(200);
    idle.note_input(later);
    assert!(!idle.expired(start + LIMIT));
    assert_eq!(idle.due(), later + LIMIT);
}
