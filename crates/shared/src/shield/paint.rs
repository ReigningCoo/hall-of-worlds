//! `Paint`: what is on a shield's face, from bare wood or metal to a coat of
//! arms (`Heraldry`, shared with ailettes).

use serde::{Deserialize, Serialize};

use crate::armour::shoulders::{Charge, Heraldry};
use crate::rng::Rng;

/// How a face is decorated (the research's looks).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Pattern {
    /// Its material as it is.
    Bare,
    /// One colour.
    Plain,
    /// Two colours, halved down the middle.
    Halves,
    Quarters,
    Cross,
    SunWheel,
    /// A coat of arms (kites, heaters, pavises).
    Arms,
    /// Rings of studs or nails (targe).
    Studs,
    /// Hammered into a raised design (rotella, Yetholm).
    Embossed,
    /// Lacquered in one colour (dhal).
    Lacquer,
    /// Strips of hide in a contrasting colour (isihlangu).
    Strips,
}

/// What is on a shield's face: a pattern in the two tinctures of its
/// heraldry (the field and the charge's colour), the charge itself only for
/// `Arms`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Paint {
    pub pattern: Pattern,
    pub heraldry: Heraldry,
}

impl Paint {
    /// A pattern from these, by how often, and its colours. The heraldry is
    /// always rolled, so every pattern rolls the same number of times.
    pub fn roll(rng: &mut Rng, patterns: &[(Pattern, u64)]) -> Self {
        let pattern = rng.pick_weighted(patterns);
        let mut heraldry = Heraldry::roll(rng);
        if pattern != Pattern::Arms && heraldry.charge == Charge::Plain {
            // Two colours to paint with, metal on colour.
            heraldry.colour = match heraldry.field.metal() {
                true => crate::armour::shoulders::Tincture::Sable,
                false => crate::armour::shoulders::Tincture::Or,
            };
        }
        Self { pattern, heraldry }
    }
}
