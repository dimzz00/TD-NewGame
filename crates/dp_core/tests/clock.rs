//! Integration tests for the `clock` module.

use dp_core::clock::{Clock, FakeClock, SystemClock};

#[test]
fn fake_clock_starts_at_given_time() {
    let clock = FakeClock::new(1_000);
    assert_eq!(clock.now_millis(), 1_000);
}

#[test]
fn fake_clock_advances_by_delta() {
    let mut clock = FakeClock::new(0);
    clock.advance(1_500);
    assert_eq!(clock.now_millis(), 1_500);
}

#[test]
fn fake_clock_can_move_backwards() {
    let mut clock = FakeClock::new(10_000);
    clock.set(500);
    assert_eq!(clock.now_millis(), 500);
}

#[test]
fn system_clock_reports_real_time() {
    let clock = SystemClock;
    let first = clock.now_millis();
    let second = clock.now_millis();
    assert!(second >= first);
    assert!(second > 0);
}
