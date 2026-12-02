//! Towers: health, levels, branches and attack behaviour.

use dp_core::big_num::BigNum;
use dp_core::grid::GridPos;
use dp_core::math::Vec2;
use dp_core::timer::Cooldown;

use crate::attack::{build_attacker, Attacker};
use crate::content::{BranchDef, TowerDef};
use crate::economy::{level_multiplier, upgrade_cost};
use crate::error::{DomainError, DomainResult};
use crate::health::Health;
use crate::level::Level;

/// An upgradable tower placed on a map slot.
pub struct Tower {
    /// Runtime instance id.
    pub id: u64,
    /// Static definition.
    pub def: TowerDef,
    /// Grid slot occupied by this tower.
    pub slot: GridPos,
    /// World position in cells.
    pub position: Vec2,
    /// Damage the tower can absorb before being destroyed.
    pub health: Health,
    /// Upgrade level.
    pub level: Level,
    /// Chosen branch, if any.
    pub branch: Option<BranchDef>,
    /// Time until the next shot.
    pub cooldown: Cooldown,
    attacker: Box<dyn Attacker>,
    stat_growth: f64,
    chain_falloff: f32,
}

impl Tower {
    /// Creates a level-1 tower with the given damage growth per level.
    pub fn new(
        id: u64,
        def: TowerDef,
        slot: GridPos,
        position: Vec2,
        stat_growth: f64,
        chain_falloff: f32,
    ) -> Self {
        let attacker = build_attacker(
            def.attack,
            def.splash_radius,
            total_chain_targets(&def, None),
            chain_falloff,
            slow_profile(&def, None),
            burn_profile(&def),
        );
        let cooldown = Cooldown::new(shot_interval(def.shots_per_second));
        let health = Health::new(def.tower_hp);
        let level = Level::new(1, def.max_level);

        Self {
            id,
            def,
            slot,
            position,
            health,
            level,
            branch: None,
            cooldown,
            attacker,
            stat_growth,
            chain_falloff,
        }
    }

    /// Damage per shot including level and branch modifiers.
    pub fn damage(&self) -> f32 {
        let level = level_multiplier(self.level.current(), self.stat_growth) as f32;
        let branch = self
            .branch
            .as_ref()
            .map(|branch| branch.damage_multiplier)
            .unwrap_or(1.0);
        self.def.damage * level * branch
    }

    /// Shots per second including the branch modifier.
    pub fn fire_rate(&self) -> f32 {
        let branch = self
            .branch
            .as_ref()
            .map(|branch| branch.fire_rate_multiplier)
            .unwrap_or(1.0);
        self.def.shots_per_second * branch
    }

    /// Attack range in grid cells.
    pub fn range(&self) -> f32 {
        let branch = self
            .branch
            .as_ref()
            .map(|branch| branch.range_multiplier)
            .unwrap_or(1.0);
        self.def.range * branch
    }

    /// Whether shots ignore armor.
    pub fn ignores_armor(&self) -> bool {
        self.def.ignores_armor
            || self
                .branch
                .as_ref()
                .is_some_and(|branch| branch.ignores_armor)
    }

    /// Fuel consumed per shot.
    pub fn fuel_per_shot(&self) -> f32 {
        self.def.fuel_per_shot
    }

    /// Slow applied by shots, if any.
    pub fn slow(&self) -> Option<(f32, f32)> {
        slow_profile(&self.def, self.branch.as_ref())
    }

    /// Burn applied by shots, if any.
    pub fn burn(&self) -> Option<(f32, f32)> {
        burn_profile(&self.def)
    }

    /// Targeting strategy for this tower.
    pub fn attacker(&self) -> &dyn Attacker {
        self.attacker.as_ref()
    }

    /// Cost to reach the next level at the current level.
    pub fn next_upgrade_cost(&self, cost_growth: f64) -> BigNum {
        upgrade_cost(self.def.cost, cost_growth, self.level.current())
    }

    /// Advances one level.
    pub fn upgrade(&mut self) -> DomainResult<()> {
        if !self.level.upgrade() {
            return Err(DomainError::MaxLevel);
        }
        self.cooldown = Cooldown::new(shot_interval(self.fire_rate()));
        Ok(())
    }

    /// Selects one of the two branches once the tower is high enough level.
    pub fn choose_branch(&mut self, branch_id: &str) -> DomainResult<()> {
        if self.branch.is_some() || self.level.current() < self.def.branch_level {
            return Err(DomainError::BranchUnavailable);
        }
        let branch = self
            .def
            .branches
            .iter()
            .find(|branch| branch.id == branch_id)
            .cloned()
            .ok_or(DomainError::BranchUnavailable)?;

        self.attacker = build_attacker(
            self.def.attack,
            self.def.splash_radius,
            total_chain_targets(&self.def, Some(&branch)),
            self.chain_falloff,
            slow_profile(&self.def, Some(&branch)),
            burn_profile(&self.def),
        );
        self.health = Health::new(self.def.tower_hp * branch.hp_multiplier);
        self.branch = Some(branch);
        Ok(())
    }
}

fn shot_interval(shots_per_second: f32) -> f32 {
    if shots_per_second <= 0.0 {
        0.0
    } else {
        1.0 / shots_per_second
    }
}

fn total_chain_targets(def: &TowerDef, branch: Option<&BranchDef>) -> u32 {
    let bonus = branch.map(|branch| branch.chain_bonus).unwrap_or(0);
    1 + def.chain_targets + bonus
}

fn slow_profile(def: &TowerDef, branch: Option<&BranchDef>) -> Option<(f32, f32)> {
    let factor = branch
        .map(|branch| branch.slow_factor)
        .filter(|factor| *factor < 1.0)
        .unwrap_or(def.slow_factor);
    if factor < 1.0 && def.slow_seconds > 0.0 {
        Some((factor, def.slow_seconds))
    } else {
        None
    }
}

fn burn_profile(def: &TowerDef) -> Option<(f32, f32)> {
    if def.burn_dps > 0.0 && def.burn_seconds > 0.0 {
        Some((def.burn_dps, def.burn_seconds))
    } else {
        None
    }
}
