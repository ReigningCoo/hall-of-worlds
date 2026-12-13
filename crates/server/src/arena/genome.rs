//! Brains as genomes for training by evolution: a random net to start from,
//! mutation (a few weights nudged) and crossover (each row of weights from
//! one parent or the other, so a hidden unit stays whole).

use shared::rng::Rng;

use crate::entities::arena_view::{HIDDEN, INPUTS, Net, OUTPUTS};

pub(super) use pair::Genome;

mod pair;

/// A net's shape: inputs, hidden units, outputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Shape {
    pub inputs: usize,
    pub hidden: usize,
    pub outputs: usize,
}

/// A mob's net, as every category's brain is.
pub(super) const MEMBER: Shape = Shape {
    inputs: INPUTS,
    hidden: HIDDEN,
    outputs: OUTPUTS,
};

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

/// A mob's net of small random weights.
#[cfg(test)]
pub(super) fn random_net(rng: &mut Rng) -> Net {
    random_shaped(rng, MEMBER)
}

/// A net of `shape` with small random weights.
pub(super) fn random_shaped(rng: &mut Rng, shape: Shape) -> Net {
    let mut weights = |count: usize| (0..count).map(|_| spread(rng, START)).collect::<Vec<_>>();
    Net {
        hidden: weights(shape.hidden * shape.inputs),
        hidden_bias: weights(shape.hidden),
        out: weights(shape.outputs * shape.hidden),
        out_bias: weights(shape.outputs),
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

/// A child of two mobs' nets (`cross_shaped`).
#[cfg(test)]
pub(super) fn cross(one: &Net, other: &Net, rng: &mut Rng) -> Net {
    cross_shaped(one, other, rng, MEMBER)
}

/// A child of `one` and `other`, both of `shape`: each hidden unit (its
/// weights and bias) and each output (likewise) from one parent or the other.
pub(super) fn cross_shaped(one: &Net, other: &Net, rng: &mut Rng, shape: Shape) -> Net {
    let Shape {
        inputs,
        hidden,
        outputs,
    } = shape;
    let mut child = one.clone();
    for unit in 0..hidden {
        if rng.next_u64() % 2 == 1 {
            let row = unit * inputs..(unit + 1) * inputs;
            child.hidden[row.clone()].copy_from_slice(&other.hidden[row]);
            child.hidden_bias[unit] = other.hidden_bias[unit];
        }
    }
    for slot in 0..outputs {
        if rng.next_u64() % 2 == 1 {
            let row = slot * hidden..(slot + 1) * hidden;
            child.out[row.clone()].copy_from_slice(&other.out[row]);
            child.out_bias[slot] = other.out_bias[slot];
        }
    }
    child
}

#[cfg(test)]
mod tests;
