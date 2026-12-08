// When the server loop of `cm ui` must stop or wake up. Pure bookkeeping (it is given the time,
// it never reads the clock), so it can be tested without a server.
//
// Two things stop the server:
// - Idle: no authorized API call for `idle`. This is also the safety net for a window that
//   disappeared without saying goodbye (the browser was killed or crashed).
// - Window closed: the page announces that it is closing. The server waits `CLOSE_GRACE` before
//   it stops, because a reload (F5) announces the same thing; any authorized API call in that
//   time (the reloaded page makes one at once) cancels the stop. A minimized window announces
//   nothing, so it keeps the server alive.

use std::time::{Duration, Instant};

/// How long the server waits after a "closing" notice before it stops.
pub const CLOSE_GRACE: Duration = Duration::from_secs(5);

const IDLE_MESSAGE: &str = "No activity: vault locked and server stopped.";
const CLOSED_MESSAGE: &str = "The window was closed: vault locked and server stopped.";

pub struct Schedule {
    idle: Duration,
    last_activity: Instant,
    stop_at: Option<Instant>,
}

impl Schedule {
    pub fn new(idle: Duration, now: Instant) -> Self {
        Self {
            idle,
            last_activity: now,
            stop_at: None,
        }
    }

    /// An authorized API call that is real use of the vault. It also cancels a pending stop:
    /// a window that is calling the server is not closed.
    pub fn note_activity(&mut self, now: Instant) {
        self.last_activity = now;
        self.stop_at = None;
    }

    /// The page announced that it is closing. It does not postpone the idle limit, and a second
    /// notice does not postpone the stop.
    pub fn note_closing(&mut self, now: Instant) {
        self.stop_at.get_or_insert(now + CLOSE_GRACE);
    }

    /// Why the server must stop now (the message for the terminal), or `None` to keep going.
    pub fn stop_reason(&self, now: Instant) -> Option<&'static str> {
        if now >= self.idle_deadline() {
            Some(IDLE_MESSAGE)
        } else if self.stop_at.is_some_and(|due| now >= due) {
            Some(CLOSED_MESSAGE)
        } else {
            None
        }
    }

    /// The moment the loop must wake up at the latest, given when the clipboard is due.
    pub fn wake_at(&self, clipboard_due: Option<Instant>) -> Instant {
        [clipboard_due, self.stop_at]
            .into_iter()
            .flatten()
            .fold(self.idle_deadline(), Instant::min)
    }

    fn idle_deadline(&self) -> Instant {
        self.last_activity + self.idle
    }
}

#[cfg(test)]
mod tests;
