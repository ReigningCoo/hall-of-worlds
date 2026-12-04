//! A dye rolled for Give Item: any dyestuff's colour, fixed.

use super::Tint;
use crate::dyestuff::Dyestuff;
use crate::potion::Liquid;
use crate::rng::Rng;

/// A fixed dye in the colour of a dyestuff or dye plant, chosen evenly.
pub fn rolled_dye(rng: &mut Rng) -> Liquid {
    let all: Vec<_> = Dyestuff::every_dyeing().collect();
    let dyeing = all[rng.range_u64(0, all.len() as u64) as usize];
    Liquid::Dye(Tint {
        colour: dyeing.colour,
        fixed: true,
    })
}
