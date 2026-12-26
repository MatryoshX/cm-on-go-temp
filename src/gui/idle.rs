// The automatic lock of the window. Pure bookkeeping (it is given the time), so it can be tested
// without a window.

use std::time::{Duration, Instant};

pub struct IdleLock {
    limit: Duration,
    last_input: Instant,
}

impl IdleLock {
    pub fn new(limit: Duration, now: Instant) -> Self {
        Self {
            limit,
            last_input: now,
        }
    }

    /// The user typed, clicked, or moved the mouse in the window.
    pub fn note_input(&mut self, now: Instant) {
        self.last_input = now;
    }

    pub fn due(&self) -> Instant {
        self.last_input + self.limit
    }

    pub fn expired(&self, now: Instant) -> bool {
        now >= self.due()
    }
}

#[cfg(test)]
mod tests;
