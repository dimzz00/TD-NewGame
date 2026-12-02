//! CLI for headless balance runs.
//!
//! Usage:
//!   dp_balance_sim [--stage 1-1] [--seeds 20] [--data data]

use std::error::Error;
use std::path::PathBuf;

use dp_balance_sim::{run_batch, SimConfig};
use dp_domain::content::ContentRepository;
use dp_infra::RonContentLoader;

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let config = parse_args()?;
    let content = RonContentLoader::new(&config.data_dir).load()?;
    let report = run_batch(&content, &config)?;

    println!(
        "Dead Perimeter balance | stage {}-{} | seeds {} | hz {}",
        config.chapter, config.stage, config.seeds, content.balance.simulation_hz
    );
    println!("seed  result  waves  kills  scrap  base_hp  seconds");
    for (seed, outcome) in report.outcomes.iter().enumerate() {
        println!(
            "{seed:>4}  {:>6}  {:>5}  {:>5}  {:>5.0}  {:>7.1}  {:>7.1}",
            if outcome.won { "WIN" } else { "LOSE" },
            outcome.waves_cleared,
            outcome.kills,
            outcome.scrap_earned.to_f64(),
            outcome.base_hp,
            outcome.seconds
        );
    }
    println!(
        "summary: win {:.0}% ({}/{}), avg waves {:.1}, avg kills {:.1}, avg scrap {:.0}, avg {:.0}s",
        report.win_rate * 100.0,
        report.wins,
        report.outcomes.len(),
        report.average_waves,
        report.average_kills,
        report.average_scrap,
        report.average_seconds
    );
    Ok(())
}

fn parse_args() -> Result<SimConfig, Box<dyn Error>> {
    let mut config = SimConfig::default();
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--stage" => {
                let value = args.next().ok_or("--stage needs a value")?;
                let (chapter, stage) = value
                    .split_once(['-', ':'])
                    .ok_or("--stage expects CHAPTER-STAGE, for example 1-2")?;
                config.chapter = chapter.parse()?;
                config.stage = stage.parse()?;
            }
            "--seeds" => {
                config.seeds = args.next().ok_or("--seeds needs a value")?.parse()?;
            }
            "--data" => {
                config.data_dir = PathBuf::from(args.next().ok_or("--data needs a value")?);
            }
            "--help" | "-h" => {
                println!("Usage: dp_balance_sim [--stage 1-1] [--seeds 20] [--data data]");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }

    if config.seeds == 0 {
        return Err("--seeds must be at least 1".into());
    }
    Ok(config)
}
