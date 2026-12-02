//! Tests for temporary status effects.

use dp_domain::status::{StatusEffectHolder, StatusKind};

#[test]
fn slow_reduces_speed_and_strongest_wins() {
    let mut holder = StatusEffectHolder::new();
    holder.apply(StatusKind::Slow, 0.6, 2.0);
    assert!((holder.speed_multiplier() - 0.6).abs() < 1e-6);

    holder.apply(StatusKind::Slow, 0.4, 1.0);
    assert!((holder.speed_multiplier() - 0.4).abs() < 1e-6);
}

#[test]
fn stun_stops_movement_completely() {
    let mut holder = StatusEffectHolder::new();
    holder.apply(StatusKind::Stun, 0.0, 1.0);
    assert_eq!(holder.speed_multiplier(), 0.0);
}

#[test]
fn burn_deals_damage_per_second_and_expires() {
    let mut holder = StatusEffectHolder::new();
    holder.apply(StatusKind::Burn, 8.0, 1.0);
    assert_eq!(holder.burn_dps(), 8.0);
    assert_eq!(holder.effects().len(), 1);

    holder.tick(1.0);
    assert!(holder.is_empty());
    assert_eq!(holder.burn_dps(), 0.0);
}

#[test]
fn refreshing_an_effect_keeps_the_longest_duration() {
    let mut holder = StatusEffectHolder::new();
    holder.apply(StatusKind::Slow, 0.5, 3.0);
    holder.apply(StatusKind::Slow, 0.5, 1.0);
    assert_eq!(holder.effects().len(), 1);
    assert_eq!(holder.effects()[0].remaining(), 3.0);
}

#[test]
fn tick_removes_only_expired_effects() {
    let mut holder = StatusEffectHolder::new();
    holder.apply(StatusKind::Burn, 5.0, 1.0);
    holder.apply(StatusKind::Slow, 0.5, 3.0);

    holder.tick(1.5);
    assert_eq!(holder.effects().len(), 1);
    assert_eq!(holder.effects()[0].kind(), StatusKind::Slow);
}

#[test]
fn negative_duration_is_ignored() {
    let mut holder = StatusEffectHolder::new();
    holder.apply(StatusKind::Slow, 0.5, -1.0);
    assert!(holder.is_empty());
}
