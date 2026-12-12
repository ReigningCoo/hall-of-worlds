//! What a blow struck (weapon damage and armour plan PR 4): the place it landed
//! on and the way it did harm, sent with the hit for the client to show, and
//! where both sides stood, for working out where it could land.

use serde::{Deserialize, Serialize};

use super::{Body, DamageType};
use crate::body::Side;
use crate::facing::Heading;
use crate::hit_location::PartKind;
use crate::vitals::Points;

/// Where a blow landed and how it harmed: `side` tells a left limb from a
/// right one (`None` for a head, a chest, a tail).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struck {
    pub part: PartKind,
    pub side: Option<Side>,
    pub damage: DamageType,
}

/// Where the attacker and its target stand, and which way the target faces,
/// for working out what of it the blow can reach (`hit_location::reachable`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub attacker: Body,
    pub target: Body,
    pub heading: Heading,
}

/// A blow that landed: its harm, and what it struck (`None` for a body with no
/// places laid out, struck as a whole with no armour).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub harm: Points,
    pub struck: Option<Struck>,
    /// The place was within the attacker's natural zone, without stretching
    /// (`hit_location::Reached::natural`): out of position otherwise (plan PR 5).
    pub natural: bool,
    /// It struck by the weapon's hidden part (`hidden.rs`).
    pub hidden: bool,
    /// It rolled a critical by skill (`critical::rolls_skill_critical`):
    /// the server doubles its harm (`Critical::Skill`).
    pub skilled: bool,
    /// The weapon skill it was struck with, as a percentage: whether a
    /// critical bleeds, and how much (`bleed.rs`).
    pub skill: u64,
    /// The family of the defender's shield, held or slung, when it was what
    /// defended against it (`Fighter::block`): its Defence leaf practises.
    pub shield: Option<crate::shield::Family>,
    /// What it met that can wear (durability plan PR 3): armour, the shield
    /// that kept some off, and the hardest of them.
    pub met: super::Met,
}

impl Hit {
    /// No harm and nothing struck: what a blow with nothing to make it does.
    pub const NONE: Self = Self {
        harm: Points::ZERO,
        struck: None,
        natural: true,
        hidden: false,
        skilled: false,
        skill: 0,
        shield: None,
        met: super::Met::FLESH,
    };
}
