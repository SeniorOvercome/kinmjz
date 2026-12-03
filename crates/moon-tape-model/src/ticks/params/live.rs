// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Live strategy values supplied to the model's automatic ranges.

/// One live strategy as the search's automatic ranges read it
/// (`ticks::params::range::Population`).
#[derive(Clone, Debug, PartialEq)]
pub struct LiveStrategy {
    /// `SignalType` — the spelling a deal's kind has (`strategy_kinds`), not the `kind` column,
    /// which spells some kinds otherwise (`PumpDetection` for `PumpsDetection`).
    pub kind: String,
    /// The asked fields the strategy's dump holds, by LOWERCASE name, in strategy format.
    pub values: std::collections::HashMap<String, String>,
}
