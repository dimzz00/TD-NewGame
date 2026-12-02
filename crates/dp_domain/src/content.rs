//! Data-driven content catalog loaded from RON files.

use std::collections::HashSet;

use serde::Deserialize;

use crate::error::{DomainError, DomainResult};

/// Global tuning values shared by simulation and progression.
#[derive(Debug, Clone, Deserialize)]
pub struct Balance {
    /// Fixed simulation ticks per second.
    pub simulation_hz: u32,
    /// Grid width in cells.
    pub grid_width: usize,
    /// Grid height in cells.
    pub grid_height: usize,
    /// Waves required per stage.
    pub waves_per_stage: usize,
    /// Scrap available when a new profile starts.
    pub starting_scrap: f64,
    /// Fuel available when a new profile starts.
    pub starting_fuel: f64,
    /// Medkits available when a new profile starts.
    pub starting_medkits: u32,
    /// Base hit points for a normal stage.
    pub base_hp: f32,
    /// Pause between waves in seconds.
    pub intermission_seconds: f32,
    /// Hard safety limit for one battle in seconds.
    pub max_battle_seconds: f32,
    /// Multiplier applied to upgrade cost per level.
    pub upgrade_cost_growth: f64,
    /// Multiplier applied to tower damage per level.
    pub upgrade_stat_growth: f64,
    /// Armor constant in `damage * K / (K + armor)`.
    pub armor_softening: f32,
    /// Damage falloff for each extra chain target.
    pub chain_damage_falloff: f32,
    /// Offline earnings stop accumulating after this many seconds.
    pub offline_cap_seconds: f64,
    /// Fraction of active income earned while offline.
    pub offline_efficiency: f64,
    /// Scrap divisor in the prestige point formula.
    pub prestige_scrap_divisor: f64,
    /// Income bonus per survivor point.
    pub prestige_bonus_per_point: f64,
    /// Minimum zombies near a position before the auto-pilot casts a skill.
    pub auto_skill_min_targets: usize,
    /// Extra speed per boss phase.
    pub boss_phase_speed_bonus: f32,
}

/// Complete content catalog.
#[derive(Debug, Clone)]
pub struct Content {
    /// Global tuning.
    pub balance: Balance,
    /// Tower catalog.
    pub towers: Vec<TowerDef>,
    /// Zombie catalog.
    pub zombies: Vec<ZombieDef>,
    /// Active skill catalog.
    pub skills: Vec<SkillDef>,
    /// Stage and wave definitions.
    pub stages: Vec<StageDef>,
}

/// Root of `towers.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct TowerCatalog {
    /// Tower entries.
    pub towers: Vec<TowerDef>,
}

/// Static definition of one tower type.
#[derive(Debug, Clone, Deserialize)]
pub struct TowerDef {
    /// Stable content id.
    pub id: String,
    /// Localization key for the name.
    pub name_key: String,
    /// Localization key for the description.
    pub description_key: String,
    /// Build cost in scrap.
    pub cost: f64,
    /// Targeting and damage strategy.
    pub attack: AttackMode,
    /// Base damage per shot.
    pub damage: f32,
    /// Range in grid cells.
    pub range: f32,
    /// Shots per second at level 1.
    pub shots_per_second: f32,
    /// Splash radius for area attacks.
    pub splash_radius: f32,
    /// Extra targets for chain attacks.
    pub chain_targets: u32,
    /// Speed multiplier applied by slow attacks (`1.0` means no slow).
    pub slow_factor: f32,
    /// Slow/stun duration in seconds.
    pub slow_seconds: f32,
    /// Burn damage per second.
    pub burn_dps: f32,
    /// Burn duration in seconds.
    pub burn_seconds: f32,
    /// Fuel consumed per shot.
    pub fuel_per_shot: f32,
    /// Whether damage ignores armor.
    pub ignores_armor: bool,
    /// Hit points of the tower itself.
    pub tower_hp: f32,
    /// Highest upgrade level.
    pub max_level: u32,
    /// Level at which a branch can be chosen.
    pub branch_level: u32,
    /// Exactly two upgrade branches.
    pub branches: Vec<BranchDef>,
}

/// One of the two level-5 upgrade branches.
#[derive(Debug, Clone, Deserialize)]
pub struct BranchDef {
    /// Stable branch id.
    pub id: String,
    /// Localization key.
    pub name_key: String,
    /// Multiplier on tower damage.
    pub damage_multiplier: f32,
    /// Multiplier on fire rate.
    pub fire_rate_multiplier: f32,
    /// Multiplier on range.
    pub range_multiplier: f32,
    /// Extra chain targets.
    pub chain_bonus: u32,
    /// Slow multiplier override (`1.0` keeps the tower value).
    pub slow_factor: f32,
    /// Multiplier on tower hit points.
    pub hp_multiplier: f32,
    /// Whether damage ignores armor.
    pub ignores_armor: bool,
}

/// Attack strategy selected by tower data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum AttackMode {
    /// One target.
    Single,
    /// Primary target plus splash.
    Area,
    /// Several targets with falloff.
    Chain,
    /// Low damage plus slow.
    Slow,
}

/// Root of `zombies.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct ZombieCatalog {
    /// Zombie entries.
    pub zombies: Vec<ZombieDef>,
}

/// Static definition of one zombie type.
#[derive(Debug, Clone, Deserialize)]
pub struct ZombieDef {
    /// Stable content id.
    pub id: String,
    /// Localization key.
    pub name_key: String,
    /// Hit points.
    pub hp: f32,
    /// Movement speed in cells per second.
    pub speed: f32,
    /// Flat armor value.
    pub armor: f32,
    /// Scrap awarded on death.
    pub scrap_reward: f64,
    /// Damage dealt to the base on arrival.
    pub base_damage: f32,
    /// Boss flag.
    pub is_boss: bool,
    /// Number of boss phases (1 for normal zombies).
    pub phases: u32,
    /// Optional special behaviour.
    pub ability: Option<AbilityDef>,
}

/// Special zombie behaviour.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct AbilityDef {
    /// Behaviour kind.
    pub kind: AbilityKind,
    /// Damage, multiplier or reduction depending on `kind`.
    pub magnitude: f32,
    /// Effect radius in cells.
    pub radius: f32,
    /// Seconds between activations (ranged abilities).
    pub interval: f32,
}

/// Supported special behaviours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum AbilityKind {
    /// Speeds up nearby zombies.
    Screamer,
    /// Explodes on death, damaging towers.
    Bloater,
    /// Periodically damages the nearest tower.
    Spitter,
    /// Takes reduced damage from long-range towers.
    Crawler,
}

/// Root of `skills.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct SkillCatalog {
    /// Skill entries.
    pub skills: Vec<SkillDef>,
}

/// Static definition of an active skill.
#[derive(Debug, Clone, Deserialize)]
pub struct SkillDef {
    /// Stable content id.
    pub id: String,
    /// Localization key.
    pub name_key: String,
    /// Cooldown in seconds.
    pub cooldown: f32,
    /// Effect applied at the tap position.
    pub effect: SkillEffect,
}

/// Skill effect parameters.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct SkillEffect {
    /// Effect kind.
    pub kind: SkillKind,
    /// Radius in grid cells.
    pub radius: f32,
    /// Immediate damage.
    pub damage: f32,
    /// Slow multiplier.
    pub multiplier: f32,
    /// Duration in seconds.
    pub seconds: f32,
}

/// Supported skill effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum SkillKind {
    /// Instant area damage.
    Airstrike,
    /// Temporary slow.
    Slow,
    /// Temporary stun.
    Stun,
}

/// Root of `stages.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct StageCatalog {
    /// Stage entries.
    pub stages: Vec<StageDef>,
}

/// One stage with paths, tower slots and waves.
#[derive(Debug, Clone, Deserialize)]
pub struct StageDef {
    /// Chapter number.
    pub chapter: u32,
    /// Stage number inside the chapter.
    pub stage: u32,
    /// Base hit points for this stage.
    pub base_hp: f32,
    /// Zombie lanes as grid waypoints.
    pub paths: Vec<Vec<(i32, i32)>>,
    /// Tower slots.
    pub slots: Vec<(i32, i32)>,
    /// Waves in order.
    pub waves: Vec<WaveDef>,
}

/// One wave definition.
#[derive(Debug, Clone, Deserialize)]
pub struct WaveDef {
    /// 1-based wave number.
    pub index: u32,
    /// Spawn groups.
    pub spawns: Vec<SpawnDef>,
}

/// One spawn group inside a wave.
#[derive(Debug, Clone, Deserialize)]
pub struct SpawnDef {
    /// Zombie content id.
    pub zombie: String,
    /// Number of zombies.
    pub count: u32,
    /// Seconds between spawns.
    pub interval: f32,
    /// Seconds before the group starts.
    pub delay: f32,
    /// Lane index into [`StageDef::paths`].
    pub lane: usize,
}

impl Content {
    /// Looks up a tower by id.
    pub fn tower(&self, id: &str) -> Option<&TowerDef> {
        self.towers.iter().find(|tower| tower.id == id)
    }

    /// Looks up a zombie by id.
    pub fn zombie(&self, id: &str) -> Option<&ZombieDef> {
        self.zombies.iter().find(|zombie| zombie.id == id)
    }

    /// Looks up a skill by id.
    pub fn skill(&self, id: &str) -> Option<&SkillDef> {
        self.skills.iter().find(|skill| skill.id == id)
    }

    /// Looks up a stage by chapter and stage number.
    pub fn stage(&self, chapter: u32, stage: u32) -> Option<&StageDef> {
        self.stages
            .iter()
            .find(|entry| entry.chapter == chapter && entry.stage == stage)
    }

    /// Validates cross-references and data ranges.
    pub fn validate(&self) -> DomainResult<()> {
        self.validate_towers()?;
        self.validate_zombies()?;
        self.validate_stages()?;
        Ok(())
    }

    fn validate_towers(&self) -> DomainResult<()> {
        if self.towers.is_empty() {
            return Err(DomainError::Content("no towers defined".into()));
        }
        let mut ids = HashSet::new();
        for tower in &self.towers {
            if !ids.insert(&tower.id) {
                return Err(DomainError::Content(format!(
                    "duplicate tower id {}",
                    tower.id
                )));
            }
            if tower.max_level == 0 || tower.branch_level > tower.max_level {
                return Err(DomainError::Content(format!(
                    "invalid levels for tower {}",
                    tower.id
                )));
            }
            if tower.branches.len() != 2 {
                return Err(DomainError::Content(format!(
                    "tower {} must have two branches",
                    tower.id
                )));
            }
        }
        Ok(())
    }

    fn validate_zombies(&self) -> DomainResult<()> {
        if self.zombies.is_empty() {
            return Err(DomainError::Content("no zombies defined".into()));
        }
        let mut ids = HashSet::new();
        for zombie in &self.zombies {
            if !ids.insert(&zombie.id) {
                return Err(DomainError::Content(format!(
                    "duplicate zombie id {}",
                    zombie.id
                )));
            }
            if zombie.hp <= 0.0 || zombie.speed <= 0.0 {
                return Err(DomainError::Content(format!(
                    "zombie {} has non-positive stats",
                    zombie.id
                )));
            }
        }
        Ok(())
    }

    fn validate_stages(&self) -> DomainResult<()> {
        if self.stages.is_empty() {
            return Err(DomainError::Content("no stages defined".into()));
        }
        let balance = &self.balance;
        let mut keys = HashSet::new();
        for stage in &self.stages {
            if !keys.insert((stage.chapter, stage.stage)) {
                return Err(DomainError::Content("duplicate stage".into()));
            }
            if stage.paths.is_empty() || stage.paths.iter().any(|path| path.len() < 2) {
                return Err(DomainError::InvalidStage(format!(
                    "{}-{} has an invalid path",
                    stage.chapter, stage.stage
                )));
            }
            if stage.waves.len() != balance.waves_per_stage {
                return Err(DomainError::InvalidStage(format!(
                    "{}-{} must have {} waves",
                    stage.chapter, stage.stage, balance.waves_per_stage
                )));
            }
            if stage.slots.iter().any(|(x, y)| {
                *x < 0
                    || *y < 0
                    || *x as usize >= balance.grid_width
                    || *y as usize >= balance.grid_height
            }) {
                return Err(DomainError::InvalidStage(format!(
                    "{}-{} has an out-of-bounds slot",
                    stage.chapter, stage.stage
                )));
            }
            for wave in &stage.waves {
                for spawn in &wave.spawns {
                    if self.zombie(&spawn.zombie).is_none() {
                        return Err(DomainError::UnknownId(spawn.zombie.clone()));
                    }
                    if spawn.count == 0 || spawn.lane >= stage.paths.len() {
                        return Err(DomainError::InvalidStage(format!(
                            "{}-{} wave {} has an invalid spawn",
                            stage.chapter, stage.stage, wave.index
                        )));
                    }
                }
            }
        }
        Ok(())
    }
}

/// Port for loading content from an external source.
pub trait ContentRepository {
    /// Loads and validates the catalog.
    fn load(&self) -> DomainResult<Content>;
}
