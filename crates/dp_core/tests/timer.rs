//! Integration tests for the `timer` module.

use dp_core::timer::{Cooldown, Stopwatch, Timer};

#[test]
fn timer_finishes_after_duration() {
    let mut timer = Timer::new(1.0);
    assert!(!timer.tick(0.4));
    assert!(!timer.finished());
    assert!(timer.tick(0.7));
    assert!(timer.finished());
}

#[test]
fn timer_clamps_elapsed_and_fraction() {
    let mut timer = Timer::new(2.0);
    timer.tick(5.0);
    assert_eq!(timer.elapsed(), 2.0);
    assert_eq!(timer.fraction(), 1.0);
}

#[test]
fn timer_reset_restarts_countdown() {
    let mut timer = Timer::new(1.0);
    timer.tick(1.0);
    timer.reset();
    assert!(!timer.finished());
    assert_eq!(timer.elapsed(), 0.0);
}

#[test]
fn negative_delta_does_not_rewind_timer() {
    let mut timer = Timer::new(1.0);
    timer.tick(0.5);
    timer.tick(-0.25);
    assert_eq!(timer.elapsed(), 0.5);
}

#[test]
fn cooldown_is_ready_after_ticking() {
    let mut cooldown = Cooldown::new(3.0);
    assert!(cooldown.ready());
    assert!(cooldown.trigger());
    assert!(!cooldown.ready());
    assert!(!cooldown.trigger());
    cooldown.tick(1.5);
    assert!(!cooldown.ready());
    cooldown.tick(1.5);
    assert!(cooldown.ready());
}

#[test]
fn cooldown_reset_makes_it_ready_immediately() {
    let mut cooldown = Cooldown::new(5.0);
    cooldown.trigger();
    cooldown.reset();
    assert!(cooldown.ready());
    assert_eq!(cooldown.remaining(), 0.0);
}

#[test]
fn stopwatch_accumulates_only_while_running() {
    let mut watch = Stopwatch::new();
    watch.start();
    watch.tick(1.0);
    watch.stop();
    watch.tick(5.0);
    assert_eq!(watch.elapsed(), 1.0);
    watch.start();
    watch.tick(0.5);
    assert_eq!(watch.elapsed(), 1.5);
    assert!(watch.is_running());
}

#[test]
fn stopwatch_reset_stops_and_zeroes() {
    let mut watch = Stopwatch::new();
    watch.start();
    watch.tick(2.0);
    watch.reset();
    assert_eq!(watch.elapsed(), 0.0);
    assert!(!watch.is_running());
}
