//! Integration tests for the `rng` module.

use dp_core::rng::GameRng;

#[test]
fn same_seed_produces_same_sequence() {
    let mut first = GameRng::from_seed(42);
    let mut second = GameRng::from_seed(42);
    for _ in 0..8 {
        assert_eq!(first.next_u64(), second.next_u64());
    }
}

#[test]
fn different_seeds_diverge() {
    let mut first = GameRng::from_seed(1);
    let mut second = GameRng::from_seed(2);
    assert_ne!(first.next_u64(), second.next_u64());
}

#[test]
fn integer_range_is_half_open() {
    let mut rng = GameRng::from_seed(7);
    for _ in 0..200 {
        let value = rng.range_i32(3, 9).expect("range is not empty");
        assert!((3..9).contains(&value));
    }
    assert!(rng.range_i32(5, 5).is_none());
}

#[test]
fn usize_range_rejects_empty_bounds() {
    let mut rng = GameRng::from_seed(11);
    assert!(rng.range_usize(0, 0).is_none());
    let value = rng.range_usize(0, 4).expect("range is not empty");
    assert!(value < 4);
}

#[test]
fn float_range_stays_inside_interval() {
    let mut rng = GameRng::from_seed(3);
    for _ in 0..200 {
        let value = rng.range_f32(-1.0, 1.0);
        assert!((-1.0..1.0).contains(&value));
    }
    assert_eq!(rng.range_f32(2.0, 2.0), 2.0);
}

#[test]
fn chance_honours_certainty() {
    let mut rng = GameRng::from_seed(5);
    assert!(!rng.chance(0.0));
    assert!(rng.chance(1.0));
    assert!(rng.chance(2.0));
    assert!(!rng.chance(-1.0));
}

#[test]
fn pick_handles_empty_and_non_empty_slices() {
    let mut rng = GameRng::from_seed(9);
    assert!(rng.pick(&[] as &[u8]).is_none());
    let items = [10, 20, 30];
    let picked = rng.pick(&items).expect("slice is not empty");
    assert!(items.contains(picked));
}
