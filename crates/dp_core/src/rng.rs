//! Seeded random number generation with reproducible sequences.

use rand::{Rng, RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;

/// Deterministic RNG wrapper used by the simulation.
///
/// ChaCha8 is portable and reproducible: the same seed yields the same
/// sequence on every device and in tests.
#[derive(Debug, Clone)]
pub struct GameRng {
    inner: ChaCha8Rng,
}

impl GameRng {
    /// Creates a generator from a 64-bit seed.
    pub fn from_seed(seed: u64) -> Self {
        Self {
            inner: ChaCha8Rng::seed_from_u64(seed),
        }
    }

    /// Next raw 32-bit value.
    pub fn next_u32(&mut self) -> u32 {
        self.inner.next_u32()
    }

    /// Next raw 64-bit value.
    pub fn next_u64(&mut self) -> u64 {
        self.inner.next_u64()
    }

    /// Uniform value in `min..max`, or `None` when the range is empty.
    pub fn range_i32(&mut self, min: i32, max: i32) -> Option<i32> {
        if min >= max {
            return None;
        }
        Some(self.inner.random_range(min..max))
    }

    /// Uniform value in `min..max`, or `None` when the range is empty.
    pub fn range_usize(&mut self, min: usize, max: usize) -> Option<usize> {
        if min >= max {
            return None;
        }
        Some(self.inner.random_range(min..max))
    }

    /// Uniform value in `min..max`; returns `min` when the range is empty.
    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        if !min.is_finite() || !max.is_finite() || max <= min {
            return min;
        }
        self.inner.random_range(min..max)
    }

    /// True with the given probability, clamped to `0.0..=1.0`.
    pub fn chance(&mut self, probability: f32) -> bool {
        if probability <= 0.0 {
            return false;
        }
        if probability >= 1.0 {
            return true;
        }
        self.inner.random::<f32>() < probability
    }

    /// Random item from a slice, or `None` when empty.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        let index = self.range_usize(0, items.len())?;
        items.get(index)
    }
}
