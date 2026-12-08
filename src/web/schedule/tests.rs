use super::*;

const IDLE: Duration = Duration::from_secs(120);

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

#[test]
fn without_a_closing_notice_only_the_idle_limit_applies() {
    let start = Instant::now();
    let schedule = Schedule::new(IDLE, start);
    assert_eq!(schedule.stop_reason(start + secs(119)), None);
    assert_eq!(schedule.stop_reason(start + IDLE), Some(IDLE_MESSAGE));
    assert_eq!(schedule.wake_at(None), start + IDLE);
}

#[test]
fn a_closing_notice_stops_the_server_after_the_grace_period() {
    let start = Instant::now();
    let mut schedule = Schedule::new(IDLE, start);
    schedule.note_closing(start + secs(10));
    assert_eq!(schedule.stop_reason(start + secs(14)), None);
    assert_eq!(schedule.stop_reason(start + secs(15)), Some(CLOSED_MESSAGE));
}

#[test]
fn a_call_during_the_grace_period_cancels_the_stop() {
    // A reload announces the closing and then calls the server again at once.
    let start = Instant::now();
    let mut schedule = Schedule::new(IDLE, start);
    schedule.note_closing(start + secs(10));
    schedule.note_activity(start + secs(11));
    assert_eq!(schedule.stop_reason(start + secs(16)), None);
    assert_eq!(schedule.wake_at(None), start + secs(11) + IDLE);

    // After the cancellation a new notice starts a new grace period.
    schedule.note_closing(start + secs(20));
    assert_eq!(schedule.stop_reason(start + secs(25)), Some(CLOSED_MESSAGE));
}

#[test]
fn a_second_notice_does_not_postpone_the_stop() {
    let start = Instant::now();
    let mut schedule = Schedule::new(IDLE, start);
    schedule.note_closing(start + secs(10));
    schedule.note_closing(start + secs(13));
    assert_eq!(schedule.stop_reason(start + secs(15)), Some(CLOSED_MESSAGE));
}

#[test]
fn a_closing_notice_does_not_postpone_the_idle_limit() {
    let start = Instant::now();
    let mut schedule = Schedule::new(secs(60), start);
    schedule.note_closing(start + secs(58));
    // Both deadlines have passed; the idle limit is reported first.
    assert_eq!(schedule.stop_reason(start + secs(63)), Some(IDLE_MESSAGE));

    let mut schedule = Schedule::new(secs(60), start);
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

    schedule.note_closing(start + secs(100));
    assert_eq!(schedule.wake_at(None), start + secs(105));
    assert_eq!(schedule.wake_at(Some(start + secs(102))), start + secs(102));
    // The idle limit is earlier than the stop of a notice that came late.
    schedule.note_activity(start + secs(10));
    schedule.note_closing(start + secs(125));
    assert_eq!(schedule.wake_at(None), start + secs(10) + IDLE);
}
