//! Temporary status effects such as burn, slow and stun.

/// Kind of temporary effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    /// Damage over time.
    Burn,
    /// Movement speed reduction.
    Slow,
    /// Complete movement stop.
    Stun,
}

/// One active effect.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatusEffect {
    kind: StatusKind,
    magnitude: f32,
    remaining: f32,
}

impl StatusEffect {
    /// Effect kind.
    pub fn kind(&self) -> StatusKind {
        self.kind
    }

    /// Strength: DPS for burn, multiplier for slow, unused for stun.
    pub fn magnitude(&self) -> f32 {
        self.magnitude
    }

    /// Seconds left.
    pub fn remaining(&self) -> f32 {
        self.remaining
    }
}

/// Collection of active effects on one entity.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct StatusEffectHolder {
    effects: Vec<StatusEffect>,
}

impl StatusEffectHolder {
    /// Creates an empty holder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds or refreshes an effect.
    ///
    /// Refreshing keeps the stronger magnitude (lower slow multiplier, higher
    /// burn DPS) and the longer remaining time, so re-applying never weakens
    /// an effect.
    pub fn apply(&mut self, kind: StatusKind, magnitude: f32, seconds: f32) {
        if seconds <= 0.0 {
            return;
        }

        if let Some(existing) = self.effects.iter_mut().find(|effect| effect.kind == kind) {
            existing.magnitude = match kind {
                StatusKind::Slow => existing.magnitude.min(magnitude),
                StatusKind::Burn => existing.magnitude.max(magnitude),
                StatusKind::Stun => 0.0,
            };
            existing.remaining = existing.remaining.max(seconds);
            return;
        }

        self.effects.push(StatusEffect {
            kind,
            magnitude,
            remaining: seconds,
        });
    }

    /// Advances timers and drops expired effects.
    pub fn tick(&mut self, delta_seconds: f32) {
        if delta_seconds <= 0.0 {
            return;
        }
        for effect in &mut self.effects {
            effect.remaining -= delta_seconds;
        }
        self.effects.retain(|effect| effect.remaining > 0.0);
    }

    /// Movement multiplier: `0.0` while stunned, otherwise the strongest slow.
    pub fn speed_multiplier(&self) -> f32 {
        let mut multiplier = 1.0_f32;
        for effect in &self.effects {
            match effect.kind {
                StatusKind::Stun => return 0.0,
                StatusKind::Slow => multiplier = multiplier.min(effect.magnitude),
                StatusKind::Burn => {}
            }
        }
        multiplier
    }

    /// Burn damage per second.
    pub fn burn_dps(&self) -> f32 {
        self.effects
            .iter()
            .filter(|effect| effect.kind == StatusKind::Burn)
            .map(|effect| effect.magnitude)
            .fold(0.0, f32::max)
    }

    /// Active effects.
    pub fn effects(&self) -> &[StatusEffect] {
        &self.effects
    }

    /// Whether no effects are active.
    pub fn is_empty(&self) -> bool {
        self.effects.is_empty()
    }
}
