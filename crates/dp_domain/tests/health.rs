//! Tests for the shared hit point component.

use dp_domain::health::Health;

#[test]
fn new_pool_starts_full() {
    let health = Health::new(100.0);
    assert_eq!(health.current(), 100.0);
    assert_eq!(health.max(), 100.0);
    assert_eq!(health.fraction(), 1.0);
    assert!(health.is_alive());
}

#[test]
fn damage_reports_applied_amount_and_clamps_at_zero() {
    let mut health = Health::new(100.0);
    assert_eq!(health.damage(30.0), 30.0);
    assert_eq!(health.current(), 70.0);
    assert_eq!(health.damage(90.0), 70.0);
    assert_eq!(health.current(), 0.0);
    assert!(!health.is_alive());
}

#[test]
fn healing_caps_at_maximum() {
    let mut health = Health::new(100.0);
    health.damage(40.0);
    assert_eq!(health.heal(10.0), 10.0);
    assert_eq!(health.heal(100.0), 30.0);
    assert_eq!(health.current(), 100.0);
}

#[test]
fn negative_damage_and_heal_are_ignored() {
    let mut health = Health::new(50.0);
    assert_eq!(health.damage(-5.0), 0.0);
    assert_eq!(health.heal(-5.0), 0.0);
    assert_eq!(health.current(), 50.0);
}

#[test]
fn fraction_tracks_remaining_hit_points() {
    let mut health = Health::new(80.0);
    health.damage(20.0);
    assert!((health.fraction() - 0.75).abs() < 1e-6);
}
