//! The colony's own net (mob combat abilities plan PR 14): the hive-level
//! brain that weighs its goals, as `brain::Net` weighs a member's intentions
//! but much smaller, a few hundred multiply-adds a hive a tick. Its weights
//! are a `brain::Net` of this shape (`data/colony.ron`).

use super::super::brain::Net;

/// How many numbers a colony is told (`inputs::NAMES`).
pub(crate) const COLONY_INPUTS: usize = 17;
/// How many hidden units.
pub(crate) const COLONY_HIDDEN: usize = 8;
/// A score for each goal it may pick (`GOALS`).
pub(crate) const COLONY_OUTPUTS: usize = 5;
/// A hidden unit never goes past this, so nothing overflows.
const HIDDEN_MOST: i64 = 100_000;

/// Whether `net` was made for a colony's shape.
pub(crate) fn fits(net: &Net) -> bool {
    net.hidden.len() == COLONY_HIDDEN * COLONY_INPUTS
        && net.hidden_bias.len() == COLONY_HIDDEN
        && net.out.len() == COLONY_OUTPUTS * COLONY_HIDDEN
        && net.out_bias.len() == COLONY_OUTPUTS
}

/// Its score for each goal given `inputs`, as `Net::run` works (weights in
/// thousandths, hidden units cut below 0), each within ± `most`.
pub(crate) fn run(net: &Net, inputs: &[i32; COLONY_INPUTS], most: i32) -> [i32; COLONY_OUTPUTS] {
    let mut hidden = [0i64; COLONY_HIDDEN];
    for (unit, value) in hidden.iter_mut().enumerate() {
        let row = &net.hidden[unit * COLONY_INPUTS..(unit + 1) * COLONY_INPUTS];
        let sum: i64 = (row.iter().zip(inputs))
            .map(|(&weight, &input)| i64::from(weight) * i64::from(input))
            .sum();
        *value = (sum / 1000 + i64::from(net.hidden_bias[unit])).clamp(0, HIDDEN_MOST);
    }
    let mut out = [0i32; COLONY_OUTPUTS];
    for (slot, value) in out.iter_mut().enumerate() {
        let row = &net.out[slot * COLONY_HIDDEN..(slot + 1) * COLONY_HIDDEN];
        let sum: i64 = (row.iter().zip(hidden))
            .map(|(&weight, unit)| i64::from(weight) * unit)
            .sum();
        let score = sum / 1000 + i64::from(net.out_bias[slot]);
        *value = score.clamp(-i64::from(most), i64::from(most)) as i32;
    }
    out
}
