//! What a ranged weapon's make can vary in besides its length, draw and
//! materials: a bow's construction and profile, a crossbow's spanning.

use serde::{Deserialize, Serialize};

use crate::material::{Category, Material};

/// How a bow is made, which follows from what its limbs are made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Construction {
    /// One piece of wood: longbows, flatbows, short bows.
    SelfBow,
    /// Strips glued together: bamboo yumi.
    Laminated,
    /// Horn on the belly, sinew on the back, wood between: short and strong.
    Composite,
    /// Steel or another metal: very rare, asking much more Strength.
    Metal,
}

impl Construction {
    /// The construction of limbs made of this.
    pub fn of(material: Material) -> Self {
        match material.category() {
            Category::Metal => Self::Metal,
            Category::Bone => Self::Composite,
            Category::Plant => Self::Laminated,
            _ => Self::SelfBow,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::SelfBow => "Self",
            Self::Laminated => "Laminated",
            Self::Composite => "Composite",
            Self::Metal => "Metal",
        }
    }
}

/// How a bow's limbs curve, unstrung.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Profile {
    /// Straight limbs: longbows and flatbows.
    Straight,
    /// Bent away from the archer along their length: Turkish bows, gakgung.
    Reflex,
    /// Only the tips curve away: Mongol bows, recurves.
    Recurve,
    /// Bent towards the archer: early bows, gentle to draw.
    Deflex,
}

/// How a crossbow is spanned: its class sets how heavy a draw it can have and
/// how much the Strength it asks is eased. Its tools are their own items
/// (ranged weapons plan PR 2), never required: without one, spanning is just
/// very slow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Spanning {
    /// Pulled back by hand, a foot in the stirrup.
    Hand,
    /// A claw on the belt, the legs straightening.
    BeltHook,
    /// A goat's foot lever.
    GoatsFoot,
    /// A belt and pulley.
    Pulley,
    /// A windlass of ropes and pulleys, put on each time.
    Windlass,
    /// A cranequin's rack and gear.
    Cranequin,
    /// A lever on top working a magazine: the repeating crossbow.
    Lever,
}

impl Spanning {
    /// The draw weights in kgf a crossbow spanned so can have (research's
    /// table, sources and estimates).
    pub const fn draw(self) -> (u16, u16) {
        match self {
            Self::Hand => (35, 70),
            Self::BeltHook => (90, 160),
            Self::GoatsFoot => (70, 110),
            Self::Pulley => (110, 150),
            Self::Windlass => (270, 340),
            Self::Cranequin => (340, 560),
            Self::Lever => (10, 20),
        }
    }

    /// How many times the draw its spanning eases what the arms must pull:
    /// the Strength it asks is for the draw divided by this. First guesses.
    pub const fn advantage(self) -> u16 {
        match self {
            Self::Hand | Self::Lever => 1,
            Self::BeltHook => 2,
            Self::GoatsFoot | Self::Pulley => 3,
            Self::Windlass => 8,
            Self::Cranequin => 10,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Hand => "Hand",
            Self::BeltHook => "Belt Hook",
            Self::GoatsFoot => "Goat's Foot",
            Self::Pulley => "Pulley",
            Self::Windlass => "Windlass",
            Self::Cranequin => "Cranequin",
            Self::Lever => "Lever",
        }
    }
}
