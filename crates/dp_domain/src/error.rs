//! Domain errors shared by the game rules.

use thiserror::Error;

/// Everything that can go wrong inside the domain layer.
#[derive(Debug, Error, PartialEq)]
pub enum DomainError {
    /// A referenced content id is not in the catalog.
    #[error("unknown content id: {0}")]
    UnknownId(String),
    /// The wallet cannot pay for the action.
    #[error("not enough scrap")]
    InsufficientScrap,
    /// The wallet has no fuel left for the shot.
    #[error("not enough fuel")]
    InsufficientFuel,
    /// No medkits remain.
    #[error("no medkits left")]
    NoMedkits,
    /// The upgrade target is already at the maximum level.
    #[error("level is at maximum")]
    MaxLevel,
    /// The branch is locked or already chosen.
    #[error("branch is not available")]
    BranchUnavailable,
    /// A path needs at least two distinct waypoints.
    #[error("path needs at least two waypoints")]
    InvalidPath,
    /// Stage data failed validation.
    #[error("invalid stage: {0}")]
    InvalidStage(String),
    /// The battle already ended.
    #[error("battle is finished")]
    BattleFinished,
    /// A skill is still cooling down.
    #[error("skill is not ready")]
    SkillNotReady,
    /// Content data is missing or inconsistent.
    #[error("content error: {0}")]
    Content(String),
}

/// Convenience result type for the domain layer.
pub type DomainResult<T> = Result<T, DomainError>;
