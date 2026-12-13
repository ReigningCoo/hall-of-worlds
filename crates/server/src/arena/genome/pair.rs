//! A genome: what training evolves for a category, its mobs' net and, for
//! hives, the colony's own net beside it (`colony`), each mutated and
//! crossed in its own shape.

use shared::rng::Rng;

use super::super::brain::Brain;
use super::{MEMBER, Shape, cross_shaped, mutate, random_shaped};
use crate::entities::arena_view::{COLONY_HIDDEN, COLONY_INPUTS, COLONY_OUTPUTS, Net};

/// The colony net's shape.
const COLONY: Shape = Shape {
    inputs: COLONY_INPUTS,
    hidden: COLONY_HIDDEN,
    outputs: COLONY_OUTPUTS,
};

/// A category's brains as one genome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::arena) struct Genome {
    /// The mobs' net (for hives, the per-caste nudges).
    pub net: Net,
    /// The colony's net, for hives only.
    pub colony: Option<Net>,
}

impl Genome {
    /// Small random weights for `brain`.
    pub(in crate::arena) fn random(brain: Brain, rng: &mut Rng) -> Self {
        let net = random_shaped(rng, MEMBER);
        let colony = (brain == Brain::Hive).then(|| random_shaped(rng, COLONY));
        Self { net, colony }
    }

    /// A few weights of each nudged.
    pub(in crate::arena) fn mutated(&self, rng: &mut Rng) -> Self {
        Self {
            net: mutate(&self.net, rng),
            colony: self.colony.as_ref().map(|colony| mutate(colony, rng)),
        }
    }

    /// A child of `self` and `other`.
    pub(in crate::arena) fn crossed(&self, other: &Self, rng: &mut Rng) -> Self {
        let colony = match (&self.colony, &other.colony) {
            (Some(one), Some(two)) => Some(cross_shaped(one, two, rng, COLONY)),
            (one, _) => one.clone(),
        };
        Self {
            net: cross_shaped(&self.net, &other.net, rng, MEMBER),
            colony,
        }
    }
}
