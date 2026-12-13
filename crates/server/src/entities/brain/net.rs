//! `Net`: a tiny network of whole numbers, inputs to one hidden layer to an
//! output per intention. About 2,000 multiply-adds a think, no floats.

use serde::{Deserialize, Serialize};

use super::inputs::{INPUTS, Inputs};
use super::outputs::OUTPUTS;

/// How many hidden units.
pub(crate) const HIDDEN: usize = 32;
/// A hidden unit never goes past this, so nothing overflows.
const HIDDEN_MOST: i64 = 100_000;
/// An output is kept within ± this (scores are in the hand-written ones' units).
pub(crate) const OUTPUT_MOST: i64 = 1000;

/// Weights in thousandths: `hidden` is `HIDDEN` rows of `INPUTS`, `out` is
/// `OUTPUTS` rows of `HIDDEN`, all flat, row after row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Net {
    pub hidden: Vec<i32>,
    pub hidden_bias: Vec<i32>,
    pub out: Vec<i32>,
    pub out_bias: Vec<i32>,
}

impl Net {
    /// Every weight 0: every output scores its bias alone (the arena's
    /// stand-in for a category's hand-written scores beside a colony net).
    pub(crate) fn zero() -> Self {
        Self {
            hidden: vec![0; HIDDEN * INPUTS],
            hidden_bias: vec![0; HIDDEN],
            out: vec![0; OUTPUTS * HIDDEN],
            out_bias: vec![0; OUTPUTS],
        }
    }

    /// Whether it was made for this many inputs, hidden units and outputs.
    pub(crate) fn fits(&self) -> bool {
        self.hidden.len() == HIDDEN * INPUTS
            && self.hidden_bias.len() == HIDDEN
            && self.out.len() == OUTPUTS * HIDDEN
            && self.out_bias.len() == OUTPUTS
    }

    /// Its score for each intention given `inputs`: each hidden unit the
    /// weighted sum of the inputs (thousandths) and its bias, below 0 cut to
    /// 0; each output the weighted sum of those and its bias.
    pub(crate) fn run(&self, inputs: &Inputs) -> [i32; OUTPUTS] {
        let mut hidden = [0i64; HIDDEN];
        for (unit, value) in hidden.iter_mut().enumerate() {
            let row = &self.hidden[unit * INPUTS..(unit + 1) * INPUTS];
            let sum: i64 = (row.iter().zip(inputs.0))
                .map(|(&weight, input)| i64::from(weight) * i64::from(input))
                .sum();
            *value = (sum / 1000 + i64::from(self.hidden_bias[unit])).clamp(0, HIDDEN_MOST);
        }
        let mut out = [0i32; OUTPUTS];
        for (slot, value) in out.iter_mut().enumerate() {
            let row = &self.out[slot * HIDDEN..(slot + 1) * HIDDEN];
            let sum: i64 = (row.iter().zip(hidden))
                .map(|(&weight, unit)| i64::from(weight) * unit)
                .sum();
            let score = sum / 1000 + i64::from(self.out_bias[slot]);
            *value = score.clamp(-OUTPUT_MOST, OUTPUT_MOST) as i32;
        }
        out
    }
}
