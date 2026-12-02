//! Attack targeting strategies (Strategy pattern).

use dp_core::math::Vec2;

use crate::content::AttackMode;

/// One zombie visible to a tower this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetView {
    /// Index into the battle's zombie list.
    pub index: usize,
    /// World position in grid cells.
    pub position: Vec2,
    /// Distance travelled along the lane; higher means closer to the base.
    pub progress: f32,
}

/// One damaged target and its damage multiplier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    /// Index into the battle's zombie list.
    pub index: usize,
    /// Multiplier applied to the tower's damage.
    pub multiplier: f32,
}

/// Result of selecting targets.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AttackPlan {
    /// Targets in application order.
    pub hits: Vec<Hit>,
    /// Burn to apply to each hit target: `(dps, seconds)`.
    pub burn: Option<(f32, f32)>,
    /// Slow to apply to each hit target: `(multiplier, seconds)`.
    pub slow: Option<(f32, f32)>,
}

/// Targeting behaviour selected by tower data.
pub trait Attacker: Send + Sync {
    /// Selects targets within `range` of `origin`.
    fn plan(&self, origin: Vec2, range: f32, targets: &[TargetView]) -> AttackPlan;
}

/// Builds the strategy matching `mode` and its data parameters.
pub fn build_attacker(
    mode: AttackMode,
    splash_radius: f32,
    chain_targets: u32,
    falloff: f32,
    slow: Option<(f32, f32)>,
    burn: Option<(f32, f32)>,
) -> Box<dyn Attacker> {
    match mode {
        AttackMode::Single => Box::new(SingleAttacker),
        AttackMode::Area => Box::new(AreaAttacker {
            splash_radius,
            burn,
        }),
        AttackMode::Chain => Box::new(ChainAttacker {
            max_targets: chain_targets.max(1),
            falloff,
        }),
        AttackMode::Slow => Box::new(SlowAttacker { slow }),
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct SingleAttacker;

impl Attacker for SingleAttacker {
    fn plan(&self, origin: Vec2, range: f32, targets: &[TargetView]) -> AttackPlan {
        let mut hits = Vec::new();
        if let Some(primary) = in_range(origin, range, targets).max_by(|left, right| {
            left.progress
                .partial_cmp(&right.progress)
                .unwrap_or(std::cmp::Ordering::Equal)
        }) {
            hits.push(Hit {
                index: primary.index,
                multiplier: 1.0,
            });
        }
        AttackPlan {
            hits,
            ..AttackPlan::default()
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct AreaAttacker {
    splash_radius: f32,
    burn: Option<(f32, f32)>,
}

impl Attacker for AreaAttacker {
    fn plan(&self, origin: Vec2, range: f32, targets: &[TargetView]) -> AttackPlan {
        let Some(primary) = in_range(origin, range, targets).max_by(|left, right| {
            left.progress
                .partial_cmp(&right.progress)
                .unwrap_or(std::cmp::Ordering::Equal)
        }) else {
            return AttackPlan::default();
        };

        let hits = targets
            .iter()
            .filter(|target| {
                target.index == primary.index
                    || target.position.distance(primary.position) <= self.splash_radius
            })
            .map(|target| Hit {
                index: target.index,
                multiplier: 1.0,
            })
            .collect();

        AttackPlan {
            hits,
            burn: self.burn,
            slow: None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct ChainAttacker {
    max_targets: u32,
    falloff: f32,
}

impl Attacker for ChainAttacker {
    fn plan(&self, origin: Vec2, range: f32, targets: &[TargetView]) -> AttackPlan {
        let mut candidates: Vec<TargetView> = in_range(origin, range, targets).copied().collect();
        candidates.sort_by(|left, right| {
            right
                .progress
                .partial_cmp(&left.progress)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let hits = candidates
            .into_iter()
            .take(self.max_targets as usize)
            .enumerate()
            .map(|(step, target)| Hit {
                index: target.index,
                multiplier: self.falloff.powi(step as i32),
            })
            .collect();

        AttackPlan {
            hits,
            burn: None,
            slow: None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct SlowAttacker {
    slow: Option<(f32, f32)>,
}

impl Attacker for SlowAttacker {
    fn plan(&self, origin: Vec2, range: f32, targets: &[TargetView]) -> AttackPlan {
        let hits = in_range(origin, range, targets)
            .map(|target| Hit {
                index: target.index,
                multiplier: 1.0,
            })
            .collect();

        AttackPlan {
            hits,
            burn: None,
            slow: self.slow,
        }
    }
}

fn in_range(origin: Vec2, range: f32, targets: &[TargetView]) -> impl Iterator<Item = &TargetView> {
    targets
        .iter()
        .filter(move |target| target.position.distance(origin) <= range)
}
