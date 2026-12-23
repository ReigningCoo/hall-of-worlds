//! What each hand of a creature is doing, from what it holds.

use shared::body::Side;

use super::super::Look;
use super::super::held::{Hold, in_hands};

/// How a hand is held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(in crate::item_art) enum Grip {
    /// Laid flat, its fingers straight: gloves in their own pictures.
    Flat,
    /// Empty, its fingers a little curled.
    #[default]
    Relaxed,
    /// Closed round something lying across the palm.
    Closed,
    /// The same, turned forwards at the wrist round something upright.
    Upright,
}

impl Grip {
    /// The grip something held this way is held in.
    pub(in crate::item_art) fn on(hold: Hold) -> Self {
        match hold {
            Hold::Forward | Hold::Hanging => Grip::Closed,
            Hold::Upright | Hold::Shield => Grip::Upright,
        }
    }
}

/// Both hands' grips.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(in crate::item_art) struct Grips {
    left: Grip,
    right: Grip,
}

impl Grips {
    pub(in crate::item_art) const FLAT: Self = Self {
        left: Grip::Flat,
        right: Grip::Flat,
    };

    /// The hands of someone with these looks, holding what they hold.
    pub(in crate::item_art) fn of(worn: &[Look]) -> Self {
        let mut grips = Self::default();
        for (side, _, hold) in in_hands(worn) {
            match side {
                Side::Left => grips.left = Grip::on(hold),
                Side::Right => grips.right = Grip::on(hold),
            }
        }
        grips
    }

    pub(in crate::item_art) fn on(&self, side: Side) -> Grip {
        match side {
            Side::Left => self.left,
            Side::Right => self.right,
        }
    }
}
