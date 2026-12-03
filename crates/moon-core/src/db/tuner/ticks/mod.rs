// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Terminal adapters and the tape replay model used by the tuner.

pub use moon_tape_model::ticks::*;

pub mod deals;
pub mod deltas;
pub mod quotes;

pub use deals::{DealsRead, read_deals};

#[cfg(test)]
mod tests;
