//! Pure game rules and entities for Dead Perimeter.
//!
//! This crate must not depend on Bevy, SQLite or platform APIs. Outbound needs
//! are expressed as traits (ports) that `dp_infra` implements.

pub mod attack;
pub mod battle;
pub mod combat;
pub mod content;
pub mod economy;
pub mod error;
pub mod events;
pub mod health;
pub mod level;
pub mod path;
pub mod skill;
pub mod status;
pub mod tower;
pub mod wave;
pub mod zombie;

pub use battle::{Battle, BattleOutcome};
pub use content::Content;
pub use error::{DomainError, DomainResult};
