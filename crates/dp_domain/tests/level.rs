//! Tests for the upgrade level component.

use dp_domain::level::Level;

#[test]
fn level_starts_at_one_and_upgrades() {
    let mut level = Level::new(1, 3);
    assert_eq!(level.current(), 1);
    assert_eq!(level.max(), 3);
    assert!(level.can_upgrade());
    assert!(level.upgrade());
    assert_eq!(level.current(), 2);
}

#[test]
fn level_stops_at_maximum() {
    let mut level = Level::new(3, 3);
    assert!(!level.can_upgrade());
    assert!(!level.upgrade());
    assert_eq!(level.current(), 3);
}

#[test]
fn level_is_clamped_into_valid_range() {
    assert_eq!(Level::new(0, 5).current(), 1);
    assert_eq!(Level::new(99, 5).current(), 5);
    assert_eq!(Level::new(2, 0).current(), 1);
}
