//! Tests for content catalog validation.

mod common;

#[test]
fn valid_fixture_content_passes_validation() {
    assert_eq!(common::content().validate(), Ok(()));
}

#[test]
fn duplicate_tower_ids_are_rejected() {
    let mut content = common::content();
    let copy = content.towers[0].clone();
    content.towers.push(copy);
    assert!(content.validate().is_err());
}

#[test]
fn spawn_referencing_unknown_zombie_is_rejected() {
    let mut content = common::content();
    content.stages[0].waves[0].spawns[0].zombie = "missing".into();
    assert!(content.validate().is_err());
}

#[test]
fn wrong_wave_count_is_rejected() {
    let mut content = common::content();
    content.stages[0].waves.pop();
    assert!(content.validate().is_err());
}
