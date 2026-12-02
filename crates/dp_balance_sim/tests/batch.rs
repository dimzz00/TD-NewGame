//! Batch simulation tests against the shipped content.

use dp_balance_sim::{run_batch, SimConfig};
use dp_domain::content::{Content, ContentRepository};
use dp_infra::RonContentLoader;

fn content() -> Content {
    RonContentLoader::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data"))
        .load()
        .expect("shipped content is valid")
}

fn config(seeds: u64) -> SimConfig {
    SimConfig {
        chapter: 1,
        stage: 1,
        seeds,
        data_dir: "data".into(),
    }
}

#[test]
fn batch_reports_one_outcome_per_seed() {
    let report = run_batch(&content(), &config(3)).expect("stage exists");

    assert_eq!(report.outcomes.len(), 3);
    assert!(report.win_rate >= 0.0 && report.win_rate <= 1.0);
    assert!(report.average_seconds > 0.0);
    assert_eq!(
        report.wins,
        report.outcomes.iter().filter(|o| o.won).count()
    );
}

#[test]
fn identical_seeds_produce_identical_reports() {
    let first = run_batch(&content(), &config(2)).expect("stage exists");
    let second = run_batch(&content(), &config(2)).expect("stage exists");
    assert_eq!(first, second);
}

#[test]
fn every_stage_can_be_simulated() {
    let content = content();
    for stage in 1..=3 {
        let mut cfg = config(1);
        cfg.stage = stage;
        let report = run_batch(&content, &cfg).expect("stage exists");
        assert_eq!(report.outcomes.len(), 1);
    }
}
