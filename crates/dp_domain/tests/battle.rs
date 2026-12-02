//! End-to-end battle tests with a minimal catalog.

mod common;

use dp_core::grid::GridPos;
use dp_core::math::Vec2;
use dp_domain::battle::Battle;
use dp_domain::DomainError;

fn battle() -> Battle {
    Battle::new(common::content(), 1, 1, 42).expect("fixture stage exists")
}

#[test]
fn tower_clears_both_waves() {
    let mut battle = battle();
    battle
        .build_tower(GridPos::new(5, 1), "gun")
        .expect("slot is free");

    let outcome = battle.run();
    assert!(outcome.won);
    assert_eq!(outcome.waves_cleared, 2);
    assert_eq!(outcome.kills, 2);
    assert_eq!(outcome.base_hp, 100.0);
}

#[test]
fn undefended_base_falls() {
    let mut battle = battle();
    let outcome = battle.run();

    assert!(!outcome.won);
    assert!(outcome.base_hp <= 0.0);
    assert_eq!(outcome.kills, 0);
}

#[test]
fn building_spends_scrap_and_rejects_occupied_slots() {
    let mut battle = battle();
    battle
        .build_tower(GridPos::new(5, 1), "gun")
        .expect("slot is free");

    assert_eq!(battle.wallet().scrap().to_string(), "900");
    assert!(battle.build_tower(GridPos::new(5, 1), "gun").is_err());
    assert_eq!(battle.towers().len(), 1);
}

#[test]
fn slots_outside_the_stage_are_rejected() {
    let mut battle = battle();
    assert!(battle.build_tower(GridPos::new(0, 0), "gun").is_err());
}

#[test]
fn unknown_tower_ids_are_rejected() {
    let mut battle = battle();
    assert!(matches!(
        battle.build_tower(GridPos::new(5, 1), "nope"),
        Err(DomainError::UnknownId(_))
    ));
}

#[test]
fn upgrading_raises_damage_and_costs_scrap() {
    let mut battle = battle();
    let index = battle
        .build_tower(GridPos::new(5, 1), "gun")
        .expect("slot is free");
    let damage_before = battle.towers()[index].damage();
    let scrap_before = battle.wallet().scrap();

    battle.upgrade_tower(index).expect("upgrade is affordable");

    assert!(battle.towers()[index].damage() > damage_before);
    assert!(battle.wallet().scrap() < scrap_before);
}

#[test]
fn branches_unlock_at_level_five() {
    let mut battle = battle();
    let index = battle
        .build_tower(GridPos::new(5, 1), "gun")
        .expect("slot is free");

    assert!(battle.choose_branch(index, "heavy").is_err());
    for _ in 0..4 {
        battle.upgrade_tower(index).expect("affordable");
    }
    battle
        .choose_branch(index, "heavy")
        .expect("branch unlocks at level five");

    assert_eq!(
        battle.towers()[index]
            .branch
            .as_ref()
            .map(|branch| branch.id.as_str()),
        Some("heavy")
    );
}

#[test]
fn airstrike_damages_spawned_zombies() {
    let mut battle = battle();
    battle.tick(0.1);
    assert_eq!(battle.zombies().len(), 1);
    let hp_before = battle.zombies()[0].health.current();

    battle
        .cast_skill(0, Vec2::new(0.0, 0.0))
        .expect("skill is ready");

    assert!(battle.zombies()[0].health.current() < hp_before);
    assert_eq!(
        battle.cast_skill(0, Vec2::new(0.0, 0.0)),
        Err(DomainError::SkillNotReady)
    );
}

#[test]
fn identical_setups_produce_identical_outcomes() {
    let run_once = || {
        let mut battle = battle();
        battle
            .build_tower(GridPos::new(5, 1), "gun")
            .expect("slot is free");
        battle.run()
    };

    assert_eq!(run_once(), run_once());
}
