//! Adapters for persistence, data loading, clock and RNG.
//!
//! Implementations here satisfy domain ports; nothing in this crate is visible
//! to the domain layer except through those traits.

pub mod content_loader;

pub use content_loader::RonContentLoader;
