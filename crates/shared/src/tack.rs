//! Pets' tack (companions' home plan PR 9, `docs/context/design/social.md`):
//! pets carry nothing of their own (owner, 2026-12-17), but a beast of Small
//! size or larger can wear a Pet Collar with a small pouch on it or
//! Panniers, a basket either side, and the animals people ride or pack (horses, donkeys, mules, camels,
//! llamas, yaks, reindeer) a Saddle with saddlebags, giving far more room.
//! Each is a worn container whose inside is the pet's pack, sized by the
//! size it was made for; one at a time. Leatherwork makes them and Inns'
//! stables sell them. Riding is for later.

mod fits;
mod form;
mod pack;
mod put_on;

pub use fits::{SADDLED, may_wear, refused_for};
pub use form::{TACK_LEATHERS, TackForm, roll_form, roll_size, tack_form};
pub use pack::{PACK_LIMITS, pack_grid};

use serde::{Deserialize, Serialize};

use crate::item::{Item, ItemKind};

/// One piece of tack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tack {
    /// A collar round the neck with a small pouch hung from it.
    Collar,
    /// Panniers: a pad over the back with a basket either side. A plain belt until
    /// animal models plan PR 4, whose name saves keep (`ItemKind::PackBelt`).
    Belt,
    /// A riding or pack saddle with saddlebags over the back.
    Saddle,
}

impl Tack {
    pub const ALL: [Self; 3] = [Self::Collar, Self::Belt, Self::Saddle];

    /// Which piece of tack a kind of item is, if any.
    pub const fn of(kind: ItemKind) -> Option<Self> {
        match kind {
            ItemKind::PetCollar => Some(Self::Collar),
            ItemKind::PackBelt => Some(Self::Belt),
            ItemKind::Saddle => Some(Self::Saddle),
            _ => None,
        }
    }

    /// Its kind of item.
    pub const fn kind(self) -> ItemKind {
        match self {
            Self::Collar => ItemKind::PetCollar,
            Self::Belt => ItemKind::PackBelt,
            Self::Saddle => ItemKind::Saddle,
        }
    }
}

impl Item {
    /// Which piece of tack it is, if any.
    pub fn tack(&self) -> Option<Tack> {
        Tack::of(self.kind)
    }
}

#[cfg(test)]
mod tests;
