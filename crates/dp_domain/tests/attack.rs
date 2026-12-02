//! Tests for attack targeting strategies.

use dp_core::math::Vec2;
use dp_domain::attack::{build_attacker, TargetView};
use dp_domain::content::AttackMode;

fn view(index: usize, x: f32, progress: f32) -> TargetView {
    TargetView {
        index,
        position: Vec2::new(x, 0.0),
        progress,
    }
}

#[test]
fn single_attacker_picks_the_leading_target_in_range() {
    let attacker = build_attacker(AttackMode::Single, 0.0, 1, 0.7, None, None);
    let targets = [view(0, 1.0, 1.0), view(1, 2.0, 5.0), view(2, 50.0, 99.0)];

    let plan = attacker.plan(Vec2::ZERO, 5.0, &targets);
    assert_eq!(plan.hits.len(), 1);
    assert_eq!(plan.hits[0].index, 1);
}

#[test]
fn out_of_range_targets_are_ignored() {
    let attacker = build_attacker(AttackMode::Single, 0.0, 1, 0.7, None, None);
    let targets = [view(0, 50.0, 1.0)];
    assert!(attacker.plan(Vec2::ZERO, 5.0, &targets).hits.is_empty());
}

#[test]
fn area_attacker_hits_splash_around_primary() {
    let attacker = build_attacker(AttackMode::Area, 1.5, 1, 0.7, None, None);
    let targets = [view(0, 2.0, 1.0), view(1, 3.0, 0.0), view(2, 9.0, 9.0)];

    let plan = attacker.plan(Vec2::ZERO, 5.0, &targets);
    let indices: Vec<usize> = plan.hits.iter().map(|hit| hit.index).collect();
    assert_eq!(indices, vec![0, 1]);
}

#[test]
fn chain_attacker_applies_falloff_per_jump() {
    let attacker = build_attacker(AttackMode::Chain, 0.0, 3, 0.5, None, None);
    let targets = [view(0, 1.0, 1.0), view(1, 2.0, 2.0), view(2, 3.0, 3.0)];

    let plan = attacker.plan(Vec2::ZERO, 5.0, &targets);
    assert_eq!(plan.hits.len(), 3);
    assert_eq!(plan.hits[0].index, 2);
    assert!((plan.hits[0].multiplier - 1.0).abs() < 1e-6);
    assert!((plan.hits[1].multiplier - 0.5).abs() < 1e-6);
    assert!((plan.hits[2].multiplier - 0.25).abs() < 1e-6);
}

#[test]
fn slow_attacker_returns_slow_for_every_target_in_range() {
    let attacker = build_attacker(AttackMode::Slow, 0.0, 1, 0.7, Some((0.5, 2.0)), None);
    let targets = [view(0, 1.0, 1.0), view(1, 2.0, 2.0)];

    let plan = attacker.plan(Vec2::ZERO, 5.0, &targets);
    assert_eq!(plan.hits.len(), 2);
    assert_eq!(plan.slow, Some((0.5, 2.0)));
}
