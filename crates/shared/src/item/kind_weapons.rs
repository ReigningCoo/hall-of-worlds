//! The weapon families kinds of item are made as (`shared::blade`,
//! `shared::ranged`, `shared::blunt`), and which kinds come in sizes.

use super::ItemKind;
use crate::blade::Family;
use crate::{blunt, ranged};

impl ItemKind {
    /// Whether it can be made at other sizes: what is worn, gems, blades,
    /// ranged and blunt weapons. Everything else is always `Medium`, whoever carries it.
    pub const fn comes_in_sizes(self) -> bool {
        self.def().wear.is_some()
            || matches!(self, Self::Gem)
            || self.blade_family().is_some()
            || self.ranged_family().is_some()
            || self.blunt_family().is_some()
    }

    /// The family of weapon this makes, for those rolled as blades.
    pub const fn blade_family(self) -> Option<Family> {
        match self {
            Self::Knife => Some(Family::Knife),
            Self::Dagger => Some(Family::Dagger),
            Self::ShortSword => Some(Family::ShortSword),
            Self::Sword => Some(Family::Sword),
            Self::Longsword => Some(Family::LongSword),
            Self::Axe => Some(Family::Axe),
            Self::Spear => Some(Family::Spear),
            Self::Polearm => Some(Family::Polearm),
            _ => None,
        }
    }

    /// The family of ranged weapon this makes (`shared::ranged`).
    pub const fn ranged_family(self) -> Option<ranged::Family> {
        use ranged::Family as F;
        Some(match self {
            Self::Bow => F::Bow,
            Self::Crossbow => F::Crossbow,
            Self::Sling => F::Sling,
            Self::ThrowingDart => F::Dart,
            Self::ThrowingClub => F::Club,
            Self::Boomerang => F::Boomerang,
            Self::Bolas => F::Bolas,
            Self::ThrowingNet => F::Net,
            Self::Lasso => F::Lasso,
            Self::Blowgun => F::Blowgun,
            Self::SpearThrower => F::SpearThrower,
            _ => return None,
        })
    }

    /// The family of blunt weapon this makes (`shared::blunt`).
    pub const fn blunt_family(self) -> Option<blunt::Family> {
        use blunt::Family as F;
        Some(match self {
            Self::Club => F::Club,
            Self::Mace => F::Mace,
            Self::Hammer => F::Hammer,
            Self::Flail => F::Flail,
            Self::ChainWeapon => F::Chain,
            Self::Staff => F::Staff,
            Self::FightingStick => F::Stick,
            Self::Whip => F::Whip,
            Self::Knuckles => F::Fist,
            _ => return None,
        })
    }
}
