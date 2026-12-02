//! Polylines used by zombies to walk from spawn to base.

use dp_core::math::Vec2;

use crate::error::{DomainError, DomainResult};

/// A polyline with precomputed segment lengths.
#[derive(Debug, Clone)]
pub struct Path {
    points: Vec<Vec2>,
    segment_lengths: Vec<f32>,
    total_length: f32,
}

impl Path {
    /// Builds a path from at least two waypoints.
    pub fn new(points: Vec<Vec2>) -> DomainResult<Self> {
        if points.len() < 2 {
            return Err(DomainError::InvalidPath);
        }

        let segment_lengths: Vec<f32> = points
            .windows(2)
            .map(|pair| pair[0].distance(pair[1]))
            .collect();
        let total_length = segment_lengths.iter().sum();

        Ok(Self {
            points,
            segment_lengths,
            total_length,
        })
    }

    /// Total length in grid cells.
    pub fn length(&self) -> f32 {
        self.total_length
    }

    /// Position at `distance` from the start, clamped to the path ends.
    pub fn sample(&self, distance: f32) -> Vec2 {
        if distance <= 0.0 {
            return self.points[0];
        }
        if distance >= self.total_length {
            return *self.points.last().unwrap_or(&self.points[0]);
        }

        let mut travelled = 0.0;
        for (index, segment) in self.segment_lengths.iter().enumerate() {
            if *segment <= f32::EPSILON {
                continue;
            }
            if distance <= travelled + segment {
                let t = (distance - travelled) / segment;
                return lerp_point(self.points[index], self.points[index + 1], t);
            }
            travelled += segment;
        }

        *self.points.last().unwrap_or(&self.points[0])
    }
}

fn lerp_point(from: Vec2, to: Vec2, t: f32) -> Vec2 {
    from + (to - from) * t
}
