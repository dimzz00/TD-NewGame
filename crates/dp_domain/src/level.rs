//! Upgrade level component.

/// Current and maximum level of an upgradable entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    current: u32,
    max: u32,
}

impl Level {
    /// Creates a level clamped into `1..=max`.
    pub fn new(current: u32, max: u32) -> Self {
        let max = max.max(1);
        Self {
            current: current.clamp(1, max),
            max,
        }
    }

    /// Current level, starting at 1.
    pub fn current(&self) -> u32 {
        self.current
    }

    /// Highest reachable level.
    pub fn max(&self) -> u32 {
        self.max
    }

    /// Whether another upgrade is possible.
    pub fn can_upgrade(&self) -> bool {
        self.current < self.max
    }

    /// Advances one level, returning `false` when already at max.
    pub fn upgrade(&mut self) -> bool {
        if !self.can_upgrade() {
            return false;
        }
        self.current += 1;
        true
    }
}
