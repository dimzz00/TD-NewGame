//! Zombies: health, movement, armor and special abilities.

use dp_core::math::Vec2;
use dp_core::timer::Cooldown;

use crate::combat::effective_damage;
use crate::content::{AbilityDef, AbilityKind, ZombieDef};
use crate::health::Health;
use crate::path::Path;
use crate::status::StatusEffectHolder;

/// Anything that walks along a lane.
pub trait Movable {
    /// Distance travelled along its lane.
    fn progress(&self) -> f32;
    /// Base speed before status effects and auras.
    fn base_speed(&self) -> f32;
}

/// One spawned zombie.
pub struct Zombie {
    /// Runtime instance id.
    pub id: u64,
    /// Static definition.
    pub def: ZombieDef,
    /// Remaining hit points.
    pub health: Health,
    /// Distance travelled along `lane`.
    pub progress: f32,
    /// Lane index into the stage paths.
    pub lane: usize,
    /// Active burn, slow and stun effects.
    pub statuses: StatusEffectHolder,
    /// Current boss phase, starting at 1.
    pub phase: u32,
    /// Cooldown for ranged abilities.
    pub attack_cooldown: Cooldown,
}

impl Zombie {
    /// Creates a zombie at the start of `lane`.
    pub fn new(id: u64, def: ZombieDef, lane: usize) -> Self {
        let interval = def
            .ability
            .as_ref()
            .map(|ability| ability.interval)
            .unwrap_or(0.0);
        let health = Health::new(def.hp);
        Self {
            id,
            def,
            health,
            progress: 0.0,
            lane,
            statuses: StatusEffectHolder::new(),
            phase: 1,
            attack_cooldown: Cooldown::new(interval),
        }
    }

    /// Special ability data, if any.
    pub fn ability(&self) -> Option<&AbilityDef> {
        self.def.ability.as_ref()
    }

    /// Whether this zombie has the given ability kind.
    pub fn has_ability(&self, kind: AbilityKind) -> bool {
        self.ability().is_some_and(|ability| ability.kind == kind)
    }

    /// Position along the lane path.
    pub fn position(&self, path: &Path) -> Vec2 {
        path.sample(self.progress)
    }

    /// Current speed after slows, stuns, auras and boss phases.
    pub fn speed(&self, aura_multiplier: f32, phase_speed_bonus: f32) -> f32 {
        let boss_bonus = if self.def.is_boss {
            (self.phase.saturating_sub(1)) as f32 * phase_speed_bonus
        } else {
            0.0
        };
        self.def.speed * self.statuses.speed_multiplier() * aura_multiplier * (1.0 + boss_bonus)
    }

    /// Recomputes the boss phase from remaining hit points.
    pub fn update_phase(&mut self) {
        if !self.def.is_boss || self.def.phases <= 1 {
            return;
        }
        let phases = self.def.phases;
        let reached = ((1.0 - self.health.fraction()) * phases as f32).floor() as u32;
        self.phase = (1 + reached).min(phases);
    }

    /// Applies damage through armor and the crawler resistance.
    pub fn take_damage(
        &mut self,
        amount: f32,
        ignores_armor: bool,
        is_tower_attack: bool,
        armor_softening: f32,
    ) -> f32 {
        let mut damage = effective_damage(amount, self.def.armor, ignores_armor, armor_softening);

        if is_tower_attack {
            if let Some(ability) = self.ability() {
                if ability.kind == AbilityKind::Crawler {
                    damage *= (1.0 - ability.magnitude).max(0.0);
                }
            }
        }

        self.health.damage(damage)
    }
}

impl Movable for Zombie {
    fn progress(&self) -> f32 {
        self.progress
    }

    fn base_speed(&self) -> f32 {
        self.def.speed
    }
}
