// When the server loop of `cm ui` must stop or wake up. Pure bookkeeping (it is given the time,
// it never reads the clock), so it can be tested without a server.
//
// Two things stop the server:
// - Idle: no authorized API call for `idle`. Only real use counts; the page's heartbeat does not,
//   or an abandoned window would never lock.
// - Window closed: the page sends a heartbeat every few seconds (`/api/ping`). Once one has
//   arrived, silence for `HEARTBEAT_TIMEOUT` means the window is gone. Before the first heartbeat
//   (for example with `--no-open`, or while the browser is starting) only the idle limit applies.

use std::time::{Duration, Instant};

/// Silence after which a window that has been pinging is considered closed. The page pings every
/// 5 seconds, so two missed pings are tolerated.
pub const HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(15);

const IDLE_MESSAGE: &str = "No activity: vault locked and server stopped.";
const CLOSED_MESSAGE: &str = "The window was closed: vault locked and server stopped.";

pub struct Schedule {
    idle: Duration,
    last_activity: Instant,
    last_ping: Option<Instant>,
}

impl Schedule {
    pub fn new(idle: Duration, now: Instant) -> Self {
        Self {
            idle,
            last_activity: now,
            last_ping: None,
        }
    }

    /// An authorized API call that is real use of the vault.
    pub fn note_activity(&mut self, now: Instant) {
        self.last_activity = now;
    }

    /// A heartbeat from the page; it does not postpone the idle limit.
    pub fn note_ping(&mut self, now: Instant) {
        self.last_ping = Some(now);
    }

    /// Why the server must stop now (the message for the terminal), or `None` to keep going.
    pub fn stop_reason(&self, now: Instant) -> Option<&'static str> {
        if now >= self.idle_deadline() {
            Some(IDLE_MESSAGE)
        } else if self.window_deadline().is_some_and(|due| now >= due) {
            Some(CLOSED_MESSAGE)
        } else {
            None
        }
    }

    /// The moment the loop must wake up at the latest, given when the clipboard is due.
    pub fn wake_at(&self, clipboard_due: Option<Instant>) -> Instant {
        [clipboard_due, self.window_deadline()]
            .into_iter()
            .flatten()
            .fold(self.idle_deadline(), Instant::min)
    }

    fn idle_deadline(&self) -> Instant {
        self.last_activity + self.idle
    }

    fn window_deadline(&self) -> Option<Instant> {
        self.last_ping.map(|ping| ping + HEARTBEAT_TIMEOUT)
    }
}

#[cfg(test)]
mod tests;
