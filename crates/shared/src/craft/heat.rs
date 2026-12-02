//! Heat for fired benches (forge, kiln, furnace), generalised from hearths
//! (owner): a step needing heat is worked only at a fired bench that is lit
//! (`crafting_bench::Craft::is_fired`, `BenchTools::is_lit`: always lit, or
//! burning kindling by the server's clock as a hearth does).

use crate::crafting_bench::BenchTools;

/// The heat a step has to hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heat {
    /// No fired bench, or one gone out.
    Cold,
    /// At a fired bench that is lit.
    Lit,
}

/// The heat at `bench` (the one faced, if any) at `now`.
pub fn heat_at(bench: Option<&BenchTools>, now: u64) -> Heat {
    match bench.is_some_and(|bench| bench.is_lit(now)) {
        true => Heat::Lit,
        false => Heat::Cold,
    }
}
