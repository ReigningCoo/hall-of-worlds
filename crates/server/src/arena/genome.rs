//! Brains as genomes for training by evolution: a random net to start from,
//! mutation (a few weights nudged) and crossover (each row of weights from
//! one parent or the other, so a hidden unit stays whole).

use shared::rng::Rng;

use crate::entities::arena_view::{HIDDEN, INPUTS, Net, OUTPUTS};

/// A new net's weights are within ± this (thousandths).
const START: i32 = 200;
/// A mutation nudges a weight by at most ± this.
const NUDGE: i32 = 150;
/// Weights are kept within ± this.
const MOST: i32 = 2000;
/// The chance (per mille) of each weight being nudged.
const MUTATE: u64 = 50;

/// A whole number from `-most` to `most`.
fn spread(rng: &mut Rng, most: i32) -> i32 {
    (rng.next_u64() % (2 * most as u64 + 1)) as i32 - most
}

/// A net of small random weights.
pub(super) fn random_net(rng: &mut Rng) -> Net {
    let mut weights = |count: usize| (0..count).map(|_| spread(rng, START)).collect::<Vec<_>>();
    Net {
        hidden: weights(HIDDEN * INPUTS),
        hidden_bias: weights(HIDDEN),
        out: weights(OUTPUTS * HIDDEN),
        out_bias: weights(OUTPUTS),
    }
}

/// `net` with about one weight in 20 nudged.
pub(super) fn mutate(net: &Net, rng: &mut Rng) -> Net {
    let mut nudged = |weights: &[i32]| -> Vec<i32> {
        (weights.iter())
            .map(|&weight| match rng.next_u64() % 1000 < MUTATE {
                true => (weight + spread(rng, NUDGE)).clamp(-MOST, MOST),
                false => weight,
            })
            .collect()
    };
    Net {
        hidden: nudged(&net.hidden),
        hidden_bias: nudged(&net.hidden_bias),
        out: nudged(&net.out),
        out_bias: nudged(&net.out_bias),
    }
}

/// A child of `one` and `other`: each hidden unit (its weights and bias)
/// and each output (likewise) from one parent or the other.
pub(super) fn cross(one: &Net, other: &Net, rng: &mut Rng) -> Net {
    let mut child = one.clone();
    for unit in 0..HIDDEN {
        if rng.next_u64() % 2 == 1 {
            let row = unit * INPUTS..(unit + 1) * INPUTS;
            child.hidden[row.clone()].copy_from_slice(&other.hidden[row]);
            child.hidden_bias[unit] = other.hidden_bias[unit];
        }
    }
    for slot in 0..OUTPUTS {
        if rng.next_u64() % 2 == 1 {
            let row = slot * HIDDEN..(slot + 1) * HIDDEN;
            child.out[row.clone()].copy_from_slice(&other.out[row]);
            child.out_bias[slot] = other.out_bias[slot];
        }
    }
    child
}

#[cfg(test)]
mod tests;
