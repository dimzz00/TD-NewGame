//! Headless auto-play and batch balancing reports.

use std::path::PathBuf;

use dp_core::big_num::BigNum;
use dp_core::grid::GridPos;
use dp_domain::battle::{Battle, BattleOutcome};
use dp_domain::content::Content;
use dp_domain::error::DomainResult;

/// Configuration for one balance run.
#[derive(Debug, Clone)]
pub struct SimConfig {
    /// Chapter number.
    pub chapter: u32,
    /// Stage number.
    pub stage: u32,
    /// Number of simulated runs.
    pub seeds: u64,
    /// Directory containing the RON files.
    pub data_dir: PathBuf,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            chapter: 1,
            stage: 1,
            seeds: 20,
            data_dir: PathBuf::from("data"),
        }
    }
}

/// Aggregate result of a batch.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchReport {
    /// Individual run outcomes.
    pub outcomes: Vec<BattleOutcome>,
    /// Number of wins.
    pub wins: usize,
    /// Wins divided by runs.
    pub win_rate: f64,
    /// Average cleared waves.
    pub average_waves: f64,
    /// Average kills.
    pub average_kills: f64,
    /// Average scrap earned.
    pub average_scrap: f64,
    /// Average simulated seconds.
    pub average_seconds: f64,
}

/// Simple policy that builds, upgrades, branches and casts skills.
pub struct AutoPilot {
    tower_ids: Vec<String>,
    next_type: usize,
    next_branch: usize,
    cost_growth: f64,
    skill_count: usize,
}

impl AutoPilot {
    /// Orders towers by cost so the cheapest defense comes online first.
    pub fn new(content: &Content) -> Self {
        let mut towers = content.towers.clone();
        towers.sort_by(|left, right| left.cost.total_cmp(&right.cost));
        Self {
            tower_ids: towers.into_iter().map(|tower| tower.id).collect(),
            next_type: 0,
            next_branch: 0,
            cost_growth: content.balance.upgrade_cost_growth,
            skill_count: content.skills.len(),
        }
    }

    /// Applies one decision step before the next simulation tick.
    pub fn tick(&mut self, battle: &mut Battle) {
        if !self.build(battle) {
            self.upgrade(battle);
        }
        self.choose_branches(battle);
        self.cast_skill(battle);
    }

    fn build(&mut self, battle: &mut Battle) -> bool {
        let slots = battle.slots().to_vec();
        let mut built_any = false;

        loop {
            let free = slots.iter().find(|(x, y)| {
                let slot = GridPos::new(*x, *y);
                !battle.towers().iter().any(|tower| tower.slot == slot)
            });
            let Some(&(x, y)) = free else {
                break;
            };

            let slot = GridPos::new(x, y);
            let mut built = false;
            for offset in 0..self.tower_ids.len() {
                let index = (self.next_type + offset) % self.tower_ids.len().max(1);
                let id = &self.tower_ids[index];
                let Some(cost) = battle.tower_cost(id) else {
                    continue;
                };
                let cost = BigNum::from_f64(cost).unwrap_or(BigNum::ZERO);
                if !battle.wallet().can_afford(&cost) {
                    continue;
                }
                if battle.build_tower(slot, id).is_ok() {
                    self.next_type = (index + 1) % self.tower_ids.len().max(1);
                    built = true;
                    built_any = true;
                    break;
                }
            }
            if !built {
                break;
            }
        }

        built_any
    }

    fn upgrade(&mut self, battle: &mut Battle) {
        let mut best: Option<(usize, f32)> = None;
        for (index, tower) in battle.towers().iter().enumerate() {
            if tower.level.current() >= tower.def.max_level {
                continue;
            }
            let cost_big = tower.next_upgrade_cost(self.cost_growth);
            if cost_big > battle.wallet().scrap() {
                continue;
            }
            let cost = cost_big.to_f64() as f32;
            if best.is_none_or(|(_, best_cost)| cost < best_cost) {
                best = Some((index, cost));
            }
        }
        if let Some((index, _)) = best {
            let _ = battle.upgrade_tower(index);
        }
    }

    fn choose_branches(&mut self, battle: &mut Battle) {
        for index in 0..battle.towers().len() {
            let tower = &battle.towers()[index];
            if tower.branch.is_some() || tower.level.current() < tower.def.branch_level {
                continue;
            }
            let branch = tower
                .def
                .branches
                .get(self.next_branch % tower.def.branches.len().max(1))
                .map(|branch| branch.id.clone());
            if let Some(branch) = branch {
                let _ = battle.choose_branch(index, &branch);
                self.next_branch += 1;
            }
        }
    }

    fn cast_skill(&mut self, battle: &mut Battle) {
        if battle.zombies().len() < 5 {
            return;
        }
        let target = battle
            .zombies()
            .iter()
            .enumerate()
            .max_by(|(_, left), (_, right)| left.progress.total_cmp(&right.progress))
            .and_then(|(index, _)| battle.zombie_position(index));
        let Some(position) = target else {
            return;
        };
        for index in 0..self.skill_count {
            if battle.cast_skill(index, position).is_ok() {
                break;
            }
        }
    }
}

/// Runs `seeds` deterministic simulations of one stage.
pub fn run_batch(content: &Content, config: &SimConfig) -> DomainResult<BatchReport> {
    let mut outcomes = Vec::new();
    for seed in 0..config.seeds {
        let mut battle = Battle::new(content.clone(), config.chapter, config.stage, seed)?;
        let mut pilot = AutoPilot::new(content);
        while battle.outcome().is_none() {
            pilot.tick(&mut battle);
            battle.tick(1.0 / content.balance.simulation_hz.max(1) as f32);
        }
        if let Some(outcome) = battle.outcome() {
            outcomes.push(outcome.clone());
        }
    }

    let runs = outcomes.len().max(1) as f64;
    let wins = outcomes.iter().filter(|outcome| outcome.won).count();
    let sum_waves: f64 = outcomes
        .iter()
        .map(|outcome| outcome.waves_cleared as f64)
        .sum();
    let sum_kills: f64 = outcomes.iter().map(|outcome| outcome.kills as f64).sum();
    let sum_scrap: f64 = outcomes
        .iter()
        .map(|outcome| outcome.scrap_earned.to_f64())
        .sum();
    let sum_seconds: f64 = outcomes.iter().map(|outcome| outcome.seconds as f64).sum();

    Ok(BatchReport {
        wins,
        win_rate: wins as f64 / runs,
        average_waves: sum_waves / runs,
        average_kills: sum_kills / runs,
        average_scrap: sum_scrap / runs,
        average_seconds: sum_seconds / runs,
        outcomes,
    })
}
