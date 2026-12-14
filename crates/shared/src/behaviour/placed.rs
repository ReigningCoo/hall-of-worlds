//! Placed bands (Bestiary plan PR 3): bands made for one of their race's
//! placed variants (bandits, hedge mages, outlaws), which chance never rolls.
//! The band's number says so: its top 16 bits are `MARK`, its lowest 16 a tag
//! of the variant's key, and the 32 between come from where it was placed.
//! Nothing is saved, as with every band. A band rolled by chance has the mark
//! and a placed variant's tag about once in 2³² times, and then is one.

use super::{Band, BandVariant};
use crate::rng::Seed;

/// The top 16 bits of a placed band's number.
const MARK: u64 = 0xBA4D;

impl Band {
    /// A band of `key`'s placed variant, its number from `seed` (each place
    /// its own band: a site's, a block's pack).
    pub fn placed(seed: Seed, key: &str) -> Self {
        let middle = seed.derive("placed band").value() & 0xFFFF_FFFF;
        Band(MARK << 48 | middle << 16 | tag(key))
    }

    /// Its placed variant among these, if it was placed for one.
    pub(super) fn placed_variant(self, variants: &[BandVariant]) -> Option<&BandVariant> {
        if self.0 >> 48 != MARK {
            return None;
        }
        let tag_here = self.0 & 0xFFFF;
        (variants.iter()).find(|variant| variant.placed && tag(&variant.key) == tag_here)
    }
}

/// A key's 16-bit tag in a placed band's number.
pub(super) fn tag(key: &str) -> u64 {
    Seed::new(0).derive(key).value() & 0xFFFF
}
