use super::*;

const IDLE: Duration = Duration::from_secs(300);

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

#[test]
fn without_a_heartbeat_only_the_idle_limit_applies() {
    let start = Instant::now();
    let schedule = Schedule::new(IDLE, start);
    assert_eq!(schedule.stop_reason(start + secs(299)), None);
    assert_eq!(schedule.stop_reason(start + IDLE), Some(IDLE_MESSAGE));
    assert_eq!(schedule.wake_at(None), start + IDLE);
}

#[test]
fn silence_after_a_heartbeat_means_the_window_is_closed() {
    let start = Instant::now();
    let mut schedule = Schedule::new(IDLE, start);
    schedule.note_ping(start + secs(5));
    assert_eq!(schedule.stop_reason(start + secs(19)), None);
    assert_eq!(schedule.stop_reason(start + secs(20)), Some(CLOSED_MESSAGE));

    // A later heartbeat moves the deadline.
    schedule.note_ping(start + secs(18));
    assert_eq!(schedule.stop_reason(start + secs(20)), None);
    assert_eq!(schedule.stop_reason(start + secs(33)), Some(CLOSED_MESSAGE));
}

#[test]
fn a_heartbeat_does_not_postpone_the_idle_limit_but_real_use_does() {
    let start = Instant::now();
    let mut schedule = Schedule::new(secs(60), start);
    for t in (5..=60).step_by(5) {
        schedule.note_ping(start + secs(t));
    }
    assert_eq!(schedule.stop_reason(start + secs(60)), Some(IDLE_MESSAGE));

    schedule.note_activity(start + secs(50));
    assert_eq!(schedule.stop_reason(start + secs(60)), None);
    assert_eq!(schedule.stop_reason(start + secs(110)), Some(IDLE_MESSAGE));
}

#[test]
fn the_loop_wakes_at_the_earliest_of_the_three_deadlines() {
    let start = Instant::now();
    let mut schedule = Schedule::new(IDLE, start);
    assert_eq!(schedule.wake_at(Some(start + secs(20))), start + secs(20));
    assert_eq!(schedule.wake_at(Some(start + secs(900))), start + IDLE);

    schedule.note_ping(start + secs(100));
    assert_eq!(schedule.wake_at(None), start + secs(115));
    assert_eq!(schedule.wake_at(Some(start + secs(110))), start + secs(110));
}
