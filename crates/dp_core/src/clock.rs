//! Time sources used by timers and offline progress.

use std::time::{SystemTime, UNIX_EPOCH};

/// Abstraction over the current wall-clock time.
///
/// Domain and application code depend on this trait so tests can use
/// [`FakeClock`] instead of sleeping.
pub trait Clock {
    /// Milliseconds since the Unix epoch.
    fn now_millis(&self) -> u64;
}

/// Wall-clock implementation backed by the operating system.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_millis(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis().try_into().unwrap_or(u64::MAX))
            .unwrap_or_default()
    }
}

/// Deterministic clock for tests.
#[derive(Debug, Default, Clone, Copy)]
pub struct FakeClock {
    now_millis: u64,
}

impl FakeClock {
    /// Creates a fake clock positioned at `start_millis`.
    pub fn new(start_millis: u64) -> Self {
        Self {
            now_millis: start_millis,
        }
    }

    /// Moves the clock forward by `millis`.
    pub fn advance(&mut self, millis: u64) {
        self.now_millis = self.now_millis.saturating_add(millis);
    }

    /// Sets the clock to an absolute value, including backwards jumps.
    pub fn set(&mut self, millis: u64) {
        self.now_millis = millis;
    }
}

impl Clock for FakeClock {
    fn now_millis(&self) -> u64 {
        self.now_millis
    }
}
