//! Tests for wave spawn scheduling.

use dp_domain::content::{SpawnDef, WaveDef};
use dp_domain::wave::WaveSchedule;

fn wave() -> WaveDef {
    WaveDef {
        index: 1,
        spawns: vec![
            SpawnDef {
                zombie: "walker".into(),
                count: 2,
                interval: 1.0,
                delay: 0.0,
                lane: 0,
            },
            SpawnDef {
                zombie: "runner".into(),
                count: 2,
                interval: 0.5,
                delay: 2.0,
                lane: 1,
            },
        ],
    }
}

#[test]
fn schedule_orders_spawns_by_time() {
    let schedule = WaveSchedule::new(&wave());
    assert_eq!(schedule.remaining(), 4);

    let mut schedule = schedule;
    let first = schedule.tick(0.1);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].zombie, "walker");
    assert_eq!(first[0].lane, 0);
}

#[test]
fn tick_releases_every_due_entry() {
    let mut schedule = WaveSchedule::new(&wave());
    let due = schedule.tick(2.1);
    assert_eq!(due.len(), 3);
    assert!(!schedule.is_done());
    let last = schedule.tick(1.0);
    assert_eq!(last.len(), 1);
    assert!(schedule.is_done());
}

#[test]
fn negative_delta_does_not_rewind_time() {
    let mut schedule = WaveSchedule::new(&wave());
    let due = schedule.tick(-1.0);
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].at, 0.0);
    assert_eq!(schedule.remaining(), 3);
}
