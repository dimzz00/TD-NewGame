//! Active skills with cooldowns.

use dp_core::timer::Cooldown;

use crate::content::SkillDef;

/// Runtime state of one active skill.
#[derive(Debug, Clone)]
pub struct ActiveSkill {
    /// Static definition.
    pub def: SkillDef,
    cooldown: Cooldown,
}

impl ActiveSkill {
    /// Creates a skill that is ready immediately.
    pub fn new(def: SkillDef) -> Self {
        let cooldown = Cooldown::new(def.cooldown);
        Self { def, cooldown }
    }

    /// Whether the skill can be cast now.
    pub fn ready(&self) -> bool {
        self.cooldown.ready()
    }

    /// Advances the cooldown.
    pub fn tick(&mut self, delta_seconds: f32) {
        self.cooldown.tick(delta_seconds);
    }

    /// Starts the cooldown when ready.
    pub fn trigger(&mut self) -> bool {
        self.cooldown.trigger()
    }
}
