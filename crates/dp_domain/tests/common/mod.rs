//! Shared fixtures for domain integration tests.
#![allow(dead_code)]

use dp_domain::content::Balance;

pub fn balance() -> Balance {
    Balance {
        simulation_hz: 30,
        grid_width: 9,
        grid_height: 14,
        waves_per_stage: 10,
        starting_scrap: 1_000.0,
        starting_fuel: 100.0,
        starting_medkits: 2,
        base_hp: 100.0,
        intermission_seconds: 3.0,
        max_battle_seconds: 600.0,
        upgrade_cost_growth: 1.15,
        upgrade_stat_growth: 1.12,
        armor_softening: 100.0,
        chain_damage_falloff: 0.7,
        offline_cap_seconds: 28_800.0,
        offline_efficiency: 0.5,
        prestige_scrap_divisor: 1_000_000.0,
        prestige_bonus_per_point: 0.1,
        auto_skill_min_targets: 5,
        boss_phase_speed_bonus: 0.2,
    }
}
use dp_domain::content::{
    AttackMode, BranchDef, Content, SkillDef, SkillEffect, SkillKind, SpawnDef, StageDef, TowerDef,
    WaveDef, ZombieDef,
};

fn gun() -> TowerDef {
    TowerDef {
        id: "gun".into(),
        name_key: "tower.gun".into(),
        description_key: "tower.gun.desc".into(),
        cost: 100.0,
        attack: AttackMode::Single,
        damage: 50.0,
        range: 10.0,
        shots_per_second: 2.0,
        splash_radius: 0.0,
        chain_targets: 0,
        slow_factor: 1.0,
        slow_seconds: 0.0,
        burn_dps: 0.0,
        burn_seconds: 0.0,
        fuel_per_shot: 0.0,
        ignores_armor: false,
        tower_hp: 100.0,
        max_level: 10,
        branch_level: 5,
        branches: vec![
            BranchDef {
                id: "heavy".into(),
                name_key: "tower.gun.heavy".into(),
                damage_multiplier: 2.0,
                fire_rate_multiplier: 1.0,
                range_multiplier: 1.0,
                chain_bonus: 0,
                slow_factor: 1.0,
                hp_multiplier: 1.0,
                ignores_armor: false,
            },
            BranchDef {
                id: "fast".into(),
                name_key: "tower.gun.fast".into(),
                damage_multiplier: 1.0,
                fire_rate_multiplier: 2.0,
                range_multiplier: 1.0,
                chain_bonus: 0,
                slow_factor: 1.0,
                hp_multiplier: 1.0,
                ignores_armor: false,
            },
        ],
    }
}

pub fn walker_def() -> ZombieDef {
    ZombieDef {
        id: "walker".into(),
        name_key: "zombie.walker".into(),
        hp: 100.0,
        speed: 1.0,
        armor: 0.0,
        scrap_reward: 10.0,
        base_damage: 60.0,
        is_boss: false,
        phases: 1,
        ability: None,
    }
}

pub fn skill_def() -> SkillDef {
    SkillDef {
        id: "airstrike".into(),
        name_key: "skill.airstrike".into(),
        cooldown: 1.0,
        effect: SkillEffect {
            kind: SkillKind::Airstrike,
            radius: 5.0,
            damage: 150.0,
            multiplier: 1.0,
            seconds: 0.0,
        },
    }
}

fn stage() -> StageDef {
    let wave = |index: u32| WaveDef {
        index,
        spawns: vec![SpawnDef {
            zombie: "walker".into(),
            count: 1,
            interval: 0.0,
            delay: 0.0,
            lane: 0,
        }],
    };

    StageDef {
        chapter: 1,
        stage: 1,
        base_hp: 100.0,
        paths: vec![vec![(0, 0), (10, 0)]],
        slots: vec![(5, 1), (5, 2)],
        waves: vec![wave(1), wave(2)],
    }
}

pub fn content() -> Content {
    let mut balance = balance();
    balance.waves_per_stage = 2;
    Content {
        balance,
        towers: vec![gun()],
        zombies: vec![walker_def()],
        skills: vec![skill_def()],
        stages: vec![stage()],
    }
}
