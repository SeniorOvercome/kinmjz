// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Shared filesystem reserve and packed-tape growth accounting.

#[cfg(test)]
pub(crate) use moon_market_record::disk::vacuum_has_room_with;
pub use moon_market_record::disk::{disk_space, reserve, spendable, vacuum_has_room};

#[cfg(test)]
mod tests;
