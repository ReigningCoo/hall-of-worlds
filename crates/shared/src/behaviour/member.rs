//! What a band member is by its band's variant (Bestiary plan PR 3): its
//! temper, whether it casts, its alignment's leaning and the placed
//! variant's key that picks its gear. All from the game's own behaviour data,
//! as `CreatureKind::temper` is, so client and server agree.

use super::{BandVariant, Behaviours, Member, Temper};
use crate::grimoire::MagicStyle;

impl Member {
    /// Its band's variant, by the game's own data.
    pub fn variant(self) -> Option<&'static BandVariant> {
        let def = Behaviours::built_in_ref().of(self.kind);
        BandVariant::rolled(&def.bands, self.band)
    }

    /// Its band's placed variant's key (`"bandits"`), if it was placed for one.
    pub fn placed_key(self) -> Option<&'static str> {
        (self.variant()).and_then(|variant| variant.placed.then_some(variant.key.as_str()))
    }

    /// How it takes to strangers: its band's own temper, else its race's.
    pub fn temper(self) -> Temper {
        (self.variant().and_then(|variant| variant.temper)).unwrap_or_else(|| self.kind.temper())
    }

    /// The style every member of its band casts in, if its band casts.
    pub fn magic(self) -> Option<MagicStyle> {
        self.variant().and_then(|variant| variant.magic)
    }

    /// Where its alignment leans: its band's own, else its race's (`None`
    /// for an animal).
    pub fn alignment_leaning(self) -> Option<i16> {
        let own = self.variant().and_then(|variant| variant.leaning);
        own.or_else(|| self.kind.alignment_leaning())
    }
}
