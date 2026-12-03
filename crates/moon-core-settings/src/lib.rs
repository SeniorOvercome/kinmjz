#![doc = include_str!("../README.md")]
// free signals: https://194-242-56-10.sslip.io/m/gh

mod coin_list;
mod model;
mod sequence;
mod wire;

pub use coin_list::split_coin_list;
pub use model::*;
pub use moonproto::{MoonClientError, shared_config::SharedConfig};
pub use sequence::{ECHO_TIMEOUT, MAX_ATTEMPTS, SharedConfigSequence, SharedConfigTransport};
pub use wire::{FieldMask, apply_core_config, core_config_from_proto, rejection_within_mask};
