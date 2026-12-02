//! Explicit state machine with a registered transition table.

use crate::error::{CoreError, CoreResult};

/// Tracks the current state and which transitions are legal.
///
/// Game flow (`Menu`, `Playing`, `Paused`, `GameOver`) lives here instead of in
/// scattered boolean flags, so illegal jumps are rejected in one place.
#[derive(Debug, Clone)]
pub struct StateMachine<S> {
    current: S,
    transitions: Vec<(S, S)>,
}

impl<S> StateMachine<S>
where
    S: Copy + Eq,
{
    /// Creates a machine in `initial`.
    pub fn new(initial: S) -> Self {
        Self {
            current: initial,
            transitions: Vec::new(),
        }
    }

    /// The current state.
    pub fn current(&self) -> S {
        self.current
    }

    /// Registers `from -> to` as legal. Registering twice is harmless.
    pub fn allow(&mut self, from: S, to: S) {
        if !self.transitions.contains(&(from, to)) {
            self.transitions.push((from, to));
        }
    }

    /// Whether `to` is reachable from the current state.
    pub fn can_transition(&self, to: S) -> bool {
        self.transitions.contains(&(self.current, to))
    }

    /// Moves to `to` when the transition is registered.
    pub fn transition(&mut self, to: S) -> CoreResult<()> {
        if !self.can_transition(to) {
            return Err(CoreError::InvalidTransition);
        }
        self.current = to;
        Ok(())
    }
}
