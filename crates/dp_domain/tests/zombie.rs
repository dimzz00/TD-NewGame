//! Tests for zombie damage, speed and boss phases.

mod common;

use dp_core::math::Vec2;
use dp_domain::path::Path;
use dp_domain::status::StatusKind;
use dp_domain::zombie::Zombie;

#[test]
fn armor_reduces_tower_damage() {
    let mut def = common::walker_def();
    def.armor = 100.0;
    let mut zombie = Zombie::new(1, def, 0);

    let dealt = zombie.take_damage(50.0, false, true, 100.0);
    assert!((dealt - 25.0).abs() < 1e-6);
}

#[test]
fn crawler_resists_tower_attacks_only() {
    let mut def = common::walker_def();
    def.ability = Some(dp_domain::content::AbilityDef {
        kind: dp_domain::content::AbilityKind::Crawler,
        magnitude: 0.4,
        radius: 0.0,
        interval: 0.0,
    });
    let mut zombie = Zombie::new(1, def.clone(), 0);

    let tower_hit = zombie.take_damage(100.0, false, true, 100.0);
    assert!((tower_hit - 60.0).abs() < 1e-4, "got {tower_hit}");

    let mut fresh = Zombie::new(2, def, 0);
    let skill_hit = fresh.take_damage(100.0, false, false, 100.0);
    assert!((skill_hit - 100.0).abs() < 1e-4, "got {skill_hit}");
}

#[test]
fn slows_and_stuns_change_speed() {
    let mut zombie = Zombie::new(1, common::walker_def(), 0);
    let base = zombie.speed(1.0, 0.0);

    zombie.statuses.apply(StatusKind::Slow, 0.5, 1.0);
    assert!((zombie.speed(1.0, 0.0) - base * 0.5).abs() < 1e-6);

    zombie.statuses.apply(StatusKind::Stun, 0.0, 1.0);
    assert_eq!(zombie.speed(1.0, 0.0), 0.0);
}

#[test]
fn boss_phase_advances_with_lost_hit_points() {
    let mut def = common::walker_def();
    def.is_boss = true;
    def.phases = 3;
    def.hp = 300.0;
    let mut zombie = Zombie::new(1, def, 0);

    assert_eq!(zombie.phase, 1);
    zombie.health.damage(120.0);
    zombie.update_phase();
    assert_eq!(zombie.phase, 2);

    zombie.health.damage(100.0);
    zombie.update_phase();
    assert_eq!(zombie.phase, 3);
}

#[test]
fn position_follows_the_lane_path() {
    let path = Path::new(vec![Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0)]).expect("valid path");
    let mut zombie = Zombie::new(1, common::walker_def(), 0);
    zombie.progress = 4.0;
    assert_eq!(zombie.position(&path), Vec2::new(4.0, 0.0));
}
