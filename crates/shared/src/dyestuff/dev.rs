//! The dyestuff Give Item and shops make: rolled from the seed, the commoner
//! more often, the same on both sides.

use super::Dyestuff;
use crate::rng::Seed;

/// A dyestuff rolled from `seed`.
pub fn dev_dyestuff(seed: Seed) -> Dyestuff {
    let options: Vec<_> = (Dyestuff::ALL.into_iter())
        .map(|dyestuff| (dyestuff, dyestuff.often()))
        .collect();
    seed.derive("dev dyestuff").rng().pick_weighted(&options)
}
