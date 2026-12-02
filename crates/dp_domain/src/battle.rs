//! Fixed-timestep battle simulation.

use dp_core::big_num::BigNum;
use dp_core::event_bus::EventBus;
use dp_core::grid::GridPos;
use dp_core::math::Vec2;

use crate::attack::TargetView;
use crate::content::{AbilityKind, Content, SkillKind, StageDef};
use crate::economy::Wallet;
use crate::error::{DomainError, DomainResult};
use crate::events::GameEvent;
use crate::path::Path;
use crate::skill::ActiveSkill;
use crate::tower::Tower;
use crate::wave::{SpawnEntry, WaveSchedule};
use crate::zombie::Zombie;

/// Result of a finished battle.
#[derive(Debug, Clone, PartialEq)]
pub struct BattleOutcome {
    /// Whether every wave was cleared.
    pub won: bool,
    /// Waves fully cleared.
    pub waves_cleared: u32,
    /// Zombies killed.
    pub kills: u32,
    /// Scrap earned during the battle.
    pub scrap_earned: BigNum,
    /// Base hit points left.
    pub base_hp: f32,
    /// Simulated seconds.
    pub seconds: f32,
}

/// Headless battle: towers, zombies, waves, skills and the base.
pub struct Battle {
    content: Content,
    stage: StageDef,
    paths: Vec<Path>,
    wallet: Wallet,
    towers: Vec<Tower>,
    zombies: Vec<Zombie>,
    skills: Vec<ActiveSkill>,
    wave_index: usize,
    schedule: Option<WaveSchedule>,
    intermission: f32,
    base_hp: f32,
    elapsed: f32,
    next_id: u64,
    seed: u64,
    kills: u32,
    scrap_earned: BigNum,
    events: EventBus<GameEvent>,
    outcome: Option<BattleOutcome>,
}

impl Battle {
    /// Starts a stage run seeded for replay.
    pub fn new(content: Content, chapter: u32, stage: u32, seed: u64) -> DomainResult<Self> {
        let stage_def = content
            .stage(chapter, stage)
            .cloned()
            .ok_or_else(|| DomainError::InvalidStage(format!("{chapter}-{stage}")))?;

        let mut paths = Vec::with_capacity(stage_def.paths.len());
        for lane in &stage_def.paths {
            paths.push(Path::new(
                lane.iter()
                    .map(|(x, y)| Vec2::new(*x as f32, *y as f32))
                    .collect(),
            )?);
        }

        let wallet = Wallet::new(&content.balance);
        let skills = content
            .skills
            .iter()
            .cloned()
            .map(ActiveSkill::new)
            .collect();
        let base_hp = stage_def.base_hp;

        Ok(Self {
            content,
            stage: stage_def,
            paths,
            wallet,
            towers: Vec::new(),
            zombies: Vec::new(),
            skills,
            wave_index: 0,
            schedule: None,
            intermission: 0.0,
            base_hp,
            elapsed: 0.0,
            next_id: 1,
            seed,
            kills: 0,
            scrap_earned: BigNum::ZERO,
            events: EventBus::new(),
            outcome: None,
        })
    }

    /// Seed used for replay and debugging.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Current wallet.
    pub fn wallet(&self) -> &Wallet {
        &self.wallet
    }

    /// Placed towers.
    pub fn towers(&self) -> &[Tower] {
        &self.towers
    }

    /// Living and pending zombies.
    pub fn zombies(&self) -> &[Zombie] {
        &self.zombies
    }

    /// Base hit points left.
    pub fn base_hp(&self) -> f32 {
        self.base_hp
    }

    /// Simulated seconds since the battle started.
    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    /// Tower slots defined by the stage.
    pub fn slots(&self) -> &[(i32, i32)] {
        &self.stage.slots
    }

    /// Build cost of a tower type.
    pub fn tower_cost(&self, id: &str) -> Option<f64> {
        self.content.tower(id).map(|tower| tower.cost)
    }

    /// World position of a zombie, used by auto-targeting.
    pub fn zombie_position(&self, index: usize) -> Option<Vec2> {
        self.zombies
            .get(index)
            .map(|zombie| self.position_of(zombie))
    }

    /// 1-based current wave, capped at the last wave.
    pub fn wave_number(&self) -> u32 {
        let last = self.stage.waves.len();
        (self.wave_index + 1).min(last).max(1) as u32
    }

    /// Outcome once the battle has ended.
    pub fn outcome(&self) -> Option<&BattleOutcome> {
        self.outcome.as_ref()
    }

    /// Event queue for presentation and achievements.
    pub fn events(&mut self) -> &mut EventBus<GameEvent> {
        &mut self.events
    }

    /// Builds a tower on a free slot.
    pub fn build_tower(&mut self, slot: GridPos, tower_id: &str) -> DomainResult<usize> {
        self.ensure_running()?;
        if !self.stage.slots.contains(&(slot.x, slot.y)) {
            return Err(DomainError::InvalidStage(String::from(
                "slot is not on the map",
            )));
        }
        if self.towers.iter().any(|tower| tower.slot == slot) {
            return Err(DomainError::InvalidStage(String::from("slot is occupied")));
        }

        let def = self
            .content
            .tower(tower_id)
            .cloned()
            .ok_or_else(|| DomainError::UnknownId(tower_id.to_owned()))?;
        let cost = BigNum::from_f64(def.cost).unwrap_or(BigNum::ZERO);
        self.wallet.spend_scrap(&cost)?;

        let balance = &self.content.balance;
        let tower = Tower::new(
            self.next_id,
            def,
            slot,
            Vec2::new(slot.x as f32, slot.y as f32),
            balance.upgrade_stat_growth,
            balance.chain_damage_falloff,
        );
        self.next_id += 1;
        let index = self.towers.len();
        self.events.publish(GameEvent::TowerBuilt {
            tower: tower.def.id.clone(),
        });
        self.towers.push(tower);
        Ok(index)
    }

    /// Upgrades a tower if the wallet can pay.
    pub fn upgrade_tower(&mut self, index: usize) -> DomainResult<()> {
        self.ensure_running()?;
        let cost = self
            .towers
            .get(index)
            .ok_or(DomainError::UnknownId(String::from("tower index")))?
            .next_upgrade_cost(self.content.balance.upgrade_cost_growth);
        self.wallet.spend_scrap(&cost)?;
        self.towers
            .get_mut(index)
            .ok_or(DomainError::UnknownId(String::from("tower index")))?
            .upgrade()
    }

    /// Chooses a branch for a tower.
    pub fn choose_branch(&mut self, index: usize, branch_id: &str) -> DomainResult<()> {
        self.ensure_running()?;
        self.towers
            .get_mut(index)
            .ok_or(DomainError::UnknownId(String::from("tower index")))?
            .choose_branch(branch_id)
    }

    /// Casts an active skill at a grid position.
    pub fn cast_skill(&mut self, index: usize, position: Vec2) -> DomainResult<()> {
        self.ensure_running()?;
        let skill = self
            .skills
            .get_mut(index)
            .ok_or(DomainError::UnknownId(String::from("skill index")))?;
        if !skill.ready() {
            return Err(DomainError::SkillNotReady);
        }
        skill.trigger();

        let effect = skill.def.effect;
        let softening = self.content.balance.armor_softening;
        for zombie in &mut self.zombies {
            let zombie_position = self
                .paths
                .get(zombie.lane)
                .map(|path| path.sample(zombie.progress))
                .unwrap_or(Vec2::ZERO);
            if zombie_position.distance(position) > effect.radius {
                continue;
            }
            match effect.kind {
                SkillKind::Airstrike => {
                    zombie.take_damage(effect.damage, false, false, softening);
                }
                SkillKind::Slow => {
                    zombie.statuses.apply(
                        crate::status::StatusKind::Slow,
                        effect.multiplier,
                        effect.seconds,
                    );
                }
                SkillKind::Stun => {
                    zombie
                        .statuses
                        .apply(crate::status::StatusKind::Stun, 0.0, effect.seconds);
                }
            }
        }

        self.events.publish(GameEvent::SkillCast {
            skill: skill.def.id.clone(),
        });
        Ok(())
    }

    /// Advances the simulation by `delta_seconds`.
    pub fn tick(&mut self, delta_seconds: f32) {
        if self.outcome.is_some() {
            return;
        }

        self.elapsed += delta_seconds.max(0.0);
        if self.elapsed > self.content.balance.max_battle_seconds {
            self.finish(false);
            return;
        }

        self.update_waves(delta_seconds);
        self.tick_statuses(delta_seconds);
        self.move_zombies(delta_seconds);
        self.towers_attack(delta_seconds);
        self.zombie_abilities(delta_seconds);
        self.cleanup();

        if self.base_hp <= 0.0 {
            self.finish(false);
            return;
        }
        self.check_wave_clear();
    }

    /// Runs at the data-defined fixed step until the battle ends.
    pub fn run(&mut self) -> BattleOutcome {
        let hz = self.content.balance.simulation_hz.max(1);
        let step = 1.0 / hz as f32;
        let max_ticks = (self.content.balance.max_battle_seconds * hz as f32) as u32 + 2;
        let mut guard = 0_u32;
        while self.outcome.is_none() && guard < max_ticks {
            self.tick(step);
            guard += 1;
        }
        if self.outcome.is_none() {
            self.finish(false);
        }
        self.outcome.clone().unwrap_or(BattleOutcome {
            won: false,
            waves_cleared: 0,
            kills: self.kills,
            scrap_earned: self.scrap_earned,
            base_hp: self.base_hp,
            seconds: self.elapsed,
        })
    }

    fn ensure_running(&self) -> DomainResult<()> {
        if self.outcome.is_some() {
            return Err(DomainError::BattleFinished);
        }
        Ok(())
    }

    fn update_waves(&mut self, delta_seconds: f32) {
        if self.schedule.is_none() {
            if self.wave_index >= self.stage.waves.len() {
                return;
            }
            if self.intermission > 0.0 {
                self.intermission = (self.intermission - delta_seconds).max(0.0);
                if self.intermission > 0.0 {
                    return;
                }
            }
            self.start_wave();
        }

        if let Some(schedule) = &mut self.schedule {
            let due: Vec<SpawnEntry> = schedule.tick(delta_seconds);
            for entry in due {
                self.spawn(entry);
            }
        }
    }

    fn start_wave(&mut self) {
        let Some(wave) = self.stage.waves.get(self.wave_index) else {
            return;
        };
        self.schedule = Some(WaveSchedule::new(wave));
        self.events
            .publish(GameEvent::WaveStarted { index: wave.index });
    }

    fn spawn(&mut self, entry: SpawnEntry) {
        let Some(def) = self.content.zombie(&entry.zombie).cloned() else {
            return;
        };
        let zombie = Zombie::new(self.next_id, def, entry.lane);
        self.next_id += 1;
        self.zombies.push(zombie);
    }

    fn tick_statuses(&mut self, delta_seconds: f32) {
        for zombie in &mut self.zombies {
            zombie.statuses.tick(delta_seconds);
            let burn = zombie.statuses.burn_dps();
            if burn > 0.0 {
                zombie.health.damage(burn * delta_seconds);
            }
            zombie.update_phase();
        }
    }

    fn move_zombies(&mut self, delta_seconds: f32) {
        let positions: Vec<Vec2> = self
            .zombies
            .iter()
            .map(|zombie| self.position_of(zombie))
            .collect();
        let auras = self.aura_multipliers(&positions);
        let phase_bonus = self.content.balance.boss_phase_speed_bonus;

        for (index, zombie) in self.zombies.iter_mut().enumerate() {
            let speed = zombie.speed(auras[index], phase_bonus);
            zombie.progress += speed * delta_seconds;
        }

        let mut survivors = Vec::with_capacity(self.zombies.len());
        for zombie in self.zombies.drain(..) {
            let length = self.paths.get(zombie.lane).map(Path::length).unwrap_or(0.0);
            if zombie.progress >= length {
                self.base_hp -= zombie.def.base_damage;
                self.events.publish(GameEvent::ZombieReachedBase {
                    zombie: zombie.def.id.clone(),
                    damage: zombie.def.base_damage,
                });
            } else {
                survivors.push(zombie);
            }
        }
        self.zombies = survivors;
    }

    fn towers_attack(&mut self, delta_seconds: f32) {
        let views: Vec<TargetView> = self
            .zombies
            .iter()
            .enumerate()
            .map(|(index, zombie)| TargetView {
                index,
                position: self.position_of(zombie),
                progress: zombie.progress,
            })
            .collect();

        for tower in &mut self.towers {
            tower.cooldown.tick(delta_seconds);
        }

        let mut shots = Vec::new();
        for (index, tower) in self.towers.iter().enumerate() {
            if !tower.cooldown.ready() {
                continue;
            }
            let plan = tower.attacker().plan(tower.position, tower.range(), &views);
            if plan.hits.is_empty() {
                continue;
            }
            if tower.fuel_per_shot() > 0.0 && self.wallet.spend_fuel(tower.fuel_per_shot()).is_err()
            {
                continue;
            }
            shots.push((index, tower.damage(), tower.ignores_armor(), plan));
        }

        for (index, ..) in &shots {
            if let Some(tower) = self.towers.get_mut(*index) {
                tower.cooldown.trigger();
            }
        }

        self.apply_shots(shots);
    }

    fn apply_shots(&mut self, shots: Vec<(usize, f32, bool, crate::attack::AttackPlan)>) {
        let softening = self.content.balance.armor_softening;
        for (_, damage, ignores_armor, plan) in shots {
            for hit in &plan.hits {
                let Some(zombie) = self.zombies.get_mut(hit.index) else {
                    continue;
                };
                zombie.take_damage(damage * hit.multiplier, ignores_armor, true, softening);
                if let Some((dps, seconds)) = plan.burn {
                    zombie
                        .statuses
                        .apply(crate::status::StatusKind::Burn, dps, seconds);
                }
                if let Some((factor, seconds)) = plan.slow {
                    zombie
                        .statuses
                        .apply(crate::status::StatusKind::Slow, factor, seconds);
                }
            }
        }
    }

    fn zombie_abilities(&mut self, delta_seconds: f32) {
        let mut shots: Vec<(usize, f32)> = Vec::new();

        for zombie in &mut self.zombies {
            if !zombie.has_ability(AbilityKind::Spitter) {
                continue;
            }
            zombie.attack_cooldown.tick(delta_seconds);
            if !zombie.attack_cooldown.ready() {
                continue;
            }
            let position = self
                .paths
                .get(zombie.lane)
                .map(|path| path.sample(zombie.progress))
                .unwrap_or(Vec2::ZERO);
            let Some(ability) = zombie.ability().copied() else {
                continue;
            };
            let target = self
                .towers
                .iter()
                .enumerate()
                .filter(|(_, tower)| tower.position.distance(position) <= ability.radius)
                .min_by(|(_, left), (_, right)| {
                    left.position
                        .distance(position)
                        .total_cmp(&right.position.distance(position))
                })
                .map(|(index, _)| index);

            if let Some(index) = target {
                zombie.attack_cooldown.trigger();
                shots.push((index, ability.magnitude));
            }
        }

        self.damage_towers(&shots);
    }

    fn damage_towers(&mut self, shots: &[(usize, f32)]) {
        for (index, damage) in shots {
            if let Some(tower) = self.towers.get_mut(*index) {
                tower.health.damage(*damage);
            }
        }

        let mut survivors = Vec::with_capacity(self.towers.len());
        for tower in self.towers.drain(..) {
            if tower.health.is_alive() {
                survivors.push(tower);
            } else {
                self.events.publish(GameEvent::TowerDestroyed {
                    tower: tower.def.id.clone(),
                });
            }
        }
        self.towers = survivors;
    }

    fn cleanup(&mut self) {
        let drained: Vec<Zombie> = std::mem::take(&mut self.zombies);
        let mut survivors = Vec::with_capacity(drained.len());
        let mut explosions: Vec<(Vec2, f32, f32)> = Vec::new();

        for zombie in drained {
            if zombie.health.is_alive() {
                survivors.push(zombie);
                continue;
            }
            let reward = BigNum::from_f64(zombie.def.scrap_reward).unwrap_or(BigNum::ZERO);
            self.wallet.add_scrap(reward);
            self.scrap_earned = self.scrap_earned + reward;
            self.kills += 1;
            self.events.publish(GameEvent::ZombieKilled {
                zombie: zombie.def.id.clone(),
                scrap: zombie.def.scrap_reward,
            });

            if let Some(ability) = zombie.ability() {
                if ability.kind == AbilityKind::Bloater {
                    let position = self.position_of(&zombie);
                    explosions.push((position, ability.magnitude, ability.radius));
                }
            }
        }

        self.zombies = survivors;
        if !explosions.is_empty() {
            let mut hits: Vec<(usize, f32)> = Vec::new();
            for (index, tower) in self.towers.iter().enumerate() {
                for (position, damage, radius) in &explosions {
                    if tower.position.distance(*position) <= *radius {
                        hits.push((index, *damage));
                    }
                }
            }
            self.damage_towers(&hits);
        }
    }

    fn check_wave_clear(&mut self) {
        let cleared = self
            .schedule
            .as_ref()
            .is_some_and(|schedule| schedule.is_done())
            && self.zombies.is_empty();
        if !cleared {
            return;
        }

        if let Some(wave) = self.stage.waves.get(self.wave_index) {
            self.events
                .publish(GameEvent::WaveCleared { index: wave.index });
        }
        self.schedule = None;
        self.wave_index += 1;

        if self.wave_index >= self.stage.waves.len() {
            self.finish(true);
        } else {
            self.intermission = self.content.balance.intermission_seconds;
        }
    }

    fn finish(&mut self, won: bool) {
        if self.outcome.is_some() {
            return;
        }
        let waves_cleared = if won {
            self.stage.waves.len() as u32
        } else {
            self.wave_index as u32
        };
        self.outcome = Some(BattleOutcome {
            won,
            waves_cleared,
            kills: self.kills,
            scrap_earned: self.scrap_earned,
            base_hp: self.base_hp,
            seconds: self.elapsed,
        });
        self.events.publish(GameEvent::BattleEnded { won });
    }

    fn position_of(&self, zombie: &Zombie) -> Vec2 {
        self.paths
            .get(zombie.lane)
            .map(|path| path.sample(zombie.progress))
            .unwrap_or(Vec2::ZERO)
    }

    fn aura_multipliers(&self, positions: &[Vec2]) -> Vec<f32> {
        let mut auras = vec![1.0_f32; positions.len()];
        for (source, zombie) in self.zombies.iter().enumerate() {
            let Some(ability) = zombie.ability() else {
                continue;
            };
            if ability.kind != AbilityKind::Screamer {
                continue;
            }
            for (target, position) in positions.iter().enumerate() {
                if source != target && position.distance(positions[source]) <= ability.radius {
                    auras[target] = auras[target].max(ability.magnitude);
                }
            }
        }
        auras
    }
}
