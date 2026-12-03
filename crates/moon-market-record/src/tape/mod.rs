// free signals: https://194-242-56-10.sslip.io/m/gh
//! Recording plans, retention, recovery planning and tape read results.

pub mod catchup;
pub mod compare;
pub mod peek;
pub mod plan;
pub mod retention;

/// The exchange identity and market used for a single recording.
pub type Key = (String, String);
