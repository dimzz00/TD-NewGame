//! Shared error types for the core utilities.

use thiserror::Error;

/// Errors produced by reusable core utilities.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreError {
    /// A floating point value was NaN or infinite where a finite value is required.
    #[error("value must be finite")]
    NonFinite,
    /// Text could not be parsed into a number.
    #[error("invalid number: {0}")]
    InvalidNumber(String),
    /// Division by zero is not defined.
    #[error("division by zero")]
    DivisionByZero,
    /// The requested state transition is not registered.
    #[error("state transition is not allowed")]
    InvalidTransition,
    /// A random choice was requested from an empty collection.
    #[error("empty range")]
    EmptyRange,
}

/// Convenience result type for core utilities.
pub type CoreResult<T> = Result<T, CoreError>;
