//! Prints wave-by-wave state for one stage; useful while tuning `data/`.

use dp_balance_sim::AutoPilot;
use dp_domain::battle::Battle;
use dp_domain::content::ContentRepository;
use dp_infra::RonContentLoader;

fn main() {
    let content = RonContentLoader::new("data").load().expect("content");
    let stage: u32 = std::env::args()
        .nth(1)
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let mut battle = Battle::new(content.clone(), 1, stage, 0).expect("stage");
    let mut pilot = AutoPilot::new(&content);
    let mut last_wave = 0;
    let mut last_report = 0.0_f64;
    let mut last_tick_report = 0.0_f32;

    while battle.outcome().is_none() {
        pilot.tick(&mut battle);
        battle.tick(1.0 / 30.0);
        let wave = battle.wave_number();
        if wave != last_wave {
            last_wave = wave;
            println!(
                "wave {wave} t={:.1} base={:.1} towers={} scrap={:.0}",
                battle.elapsed(),
                battle.base_hp(),
                battle.towers().len(),
                battle.wallet().scrap().to_f64()
            );
        }
        if wave >= 9 && battle.elapsed() - last_tick_report > 5.0 {
            last_tick_report = battle.elapsed();
            let boss_hp = battle
                .zombies()
                .iter()
                .find(|zombie| zombie.def.is_boss)
                .map(|zombie| zombie.health.current())
                .unwrap_or(0.0);
            println!(
                "    t={:.0} base={:.0} zombies={} boss_hp={boss_hp:.0}",
                battle.elapsed(),
                battle.base_hp(),
                battle.zombies().len()
            );
        }
        let now = battle.wallet().scrap().to_f64();
        if battle.outcome().is_none() && battle.towers().len() < 10 && now - last_report > 500.0 {
            last_report = now;
            println!(
                "  t={:.1} scrap={now:.0} towers={}",
                battle.elapsed(),
                battle.towers().len()
            );
        }
    }
    println!("outcome: {:?}", battle.outcome());
}
