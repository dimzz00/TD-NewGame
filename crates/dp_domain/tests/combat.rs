//! Tests for armor math.

use dp_domain::combat::effective_damage;

#[test]
fn armor_reduces_damage_with_softening_curve() {
    let damage = effective_damage(100.0, 25.0, false, 100.0);
    assert!((damage - 80.0).abs() < 1e-6);
}

#[test]
fn armor_piercing_ignores_reduction() {
    assert_eq!(effective_damage(100.0, 500.0, true, 100.0), 100.0);
}

#[test]
fn zero_or_negative_damage_stays_zero() {
    assert_eq!(effective_damage(0.0, 50.0, false, 100.0), 0.0);
    assert_eq!(effective_damage(-10.0, 50.0, false, 100.0), 0.0);
}
