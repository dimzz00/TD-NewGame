//! Countdown, cooldown and stopwatch helpers.

/// Counts up to a fixed duration and reports when it completes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timer {
    duration: f32,
    elapsed: f32,
}

impl Timer {
    /// Creates a timer that completes after `duration` seconds.
    ///
    /// Negative durations are treated as zero.
    pub fn new(duration: f32) -> Self {
        Self {
            duration: duration.max(0.0),
            elapsed: 0.0,
        }
    }

    /// Advances the timer, returning `true` once it is finished.
    pub fn tick(&mut self, delta_seconds: f32) -> bool {
        self.elapsed = (self.elapsed + delta_seconds.max(0.0)).min(self.duration);
        self.finished()
    }

    /// Seconds accumulated so far, clamped to the duration.
    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    /// Total duration in seconds.
    pub fn duration(&self) -> f32 {
        self.duration
    }

    /// Completion ratio in `0.0..=1.0`.
    pub fn fraction(&self) -> f32 {
        if self.duration <= 0.0 {
            1.0
        } else {
            (self.elapsed / self.duration).clamp(0.0, 1.0)
        }
    }

    /// Whether the timer has completed.
    pub fn finished(&self) -> bool {
        self.elapsed >= self.duration
    }

    /// Restarts the timer with its original duration.
    pub fn reset(&mut self) {
        self.elapsed = 0.0;
    }
}

/// A reusable countdown: ready, wait, ready again.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cooldown {
    duration: f32,
    remaining: f32,
}

impl Cooldown {
    /// Creates a cooldown that is ready immediately.
    pub fn new(duration: f32) -> Self {
        Self {
            duration: duration.max(0.0),
            remaining: 0.0,
        }
    }

    /// Advances the cooldown.
    pub fn tick(&mut self, delta_seconds: f32) {
        self.remaining = (self.remaining - delta_seconds.max(0.0)).max(0.0);
    }

    /// Whether the cooldown can be triggered now.
    pub fn ready(&self) -> bool {
        self.remaining <= 0.0
    }

    /// Triggers the cooldown if ready, returning whether it fired.
    pub fn trigger(&mut self) -> bool {
        if !self.ready() {
            return false;
        }
        self.remaining = self.duration;
        true
    }

    /// Seconds left before the cooldown is ready.
    pub fn remaining(&self) -> f32 {
        self.remaining
    }

    /// Ends the cooldown immediately.
    pub fn reset(&mut self) {
        self.remaining = 0.0;
    }
}

/// Accumulates elapsed time only while running.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Stopwatch {
    elapsed: f32,
    running: bool,
}

impl Stopwatch {
    /// Creates a stopped stopwatch at zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts accumulating time.
    pub fn start(&mut self) {
        self.running = true;
    }

    /// Stops accumulating time.
    pub fn stop(&mut self) {
        self.running = false;
    }

    /// Advances the stopwatch when it is running.
    pub fn tick(&mut self, delta_seconds: f32) {
        if self.running {
            self.elapsed += delta_seconds.max(0.0);
        }
    }

    /// Total accumulated seconds.
    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    /// Whether time is currently accumulating.
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Stops the watch and clears the accumulated time.
    pub fn reset(&mut self) {
        self.elapsed = 0.0;
        self.running = false;
    }
}
