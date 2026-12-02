//! Hit points shared by towers and zombies.

/// Current and maximum hit points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Health {
    current: f32,
    max: f32,
}

impl Health {
    /// Creates a fully healed pool. Negative maxima become zero.
    pub fn new(max: f32) -> Self {
        let max = max.max(0.0);
        Self { current: max, max }
    }

    /// Current hit points.
    pub fn current(&self) -> f32 {
        self.current
    }

    /// Maximum hit points.
    pub fn max(&self) -> f32 {
        self.max
    }

    /// Remaining fraction in `0.0..=1.0`.
    pub fn fraction(&self) -> f32 {
        if self.max <= 0.0 {
            0.0
        } else {
            (self.current / self.max).clamp(0.0, 1.0)
        }
    }

    /// Whether the pool still has hit points.
    pub fn is_alive(&self) -> bool {
        self.current > 0.0
    }

    /// Applies damage and returns how much was actually removed.
    pub fn damage(&mut self, amount: f32) -> f32 {
        if amount <= 0.0 {
            return 0.0;
        }
        let applied = amount.min(self.current);
        self.current -= applied;
        applied
    }

    /// Restores hit points and returns how much was actually healed.
    pub fn heal(&mut self, amount: f32) -> f32 {
        if amount <= 0.0 {
            return 0.0;
        }
        let healed = amount.min(self.max - self.current);
        self.current += healed;
        healed
    }
}
