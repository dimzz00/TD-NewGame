//! Wave spawn scheduling.

use crate::content::{SpawnDef, WaveDef};

/// One spawn scheduled at an absolute time inside a wave.
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnEntry {
    /// Zombie content id.
    pub zombie: String,
    /// Seconds after the wave started.
    pub at: f32,
    /// Lane index.
    pub lane: usize,
}

/// Expands spawn groups into a deterministic timeline.
#[derive(Debug, Clone)]
pub struct WaveSchedule {
    entries: Vec<SpawnEntry>,
    next: usize,
    elapsed: f32,
}

impl WaveSchedule {
    /// Expands `def` into one entry per zombie, sorted by spawn time.
    pub fn new(def: &WaveDef) -> Self {
        let mut entries = Vec::new();
        for spawn in &def.spawns {
            expand(spawn, &mut entries);
        }
        entries.sort_by(|left, right| left.at.total_cmp(&right.at));
        Self {
            entries,
            next: 0,
            elapsed: 0.0,
        }
    }

    /// Advances the clock and returns every entry that became due.
    pub fn tick(&mut self, delta_seconds: f32) -> Vec<SpawnEntry> {
        self.elapsed += delta_seconds.max(0.0);
        let mut due = Vec::new();
        while let Some(entry) = self.entries.get(self.next) {
            if entry.at > self.elapsed {
                break;
            }
            due.push(entry.clone());
            self.next += 1;
        }
        due
    }

    /// Whether every entry has been released.
    pub fn is_done(&self) -> bool {
        self.next >= self.entries.len()
    }

    /// Entries not released yet.
    pub fn remaining(&self) -> usize {
        self.entries.len().saturating_sub(self.next)
    }
}

fn expand(spawn: &SpawnDef, entries: &mut Vec<SpawnEntry>) {
    for step in 0..spawn.count {
        entries.push(SpawnEntry {
            zombie: spawn.zombie.clone(),
            at: spawn.delay + spawn.interval * step as f32,
            lane: spawn.lane,
        });
    }
}
