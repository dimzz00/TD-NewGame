//! `dp_core` public API.

pub mod big_num;
pub mod clock;
pub mod error;
pub mod event_bus;
pub mod grid;
pub mod locale;
pub mod math;
pub mod pool;
pub mod rng;
pub mod state_machine;
pub mod timer;

pub use error::{CoreError, CoreResult};
