//! What a creature model holds in each hand, for its swings (animation plan
//! PR 3): worked out by `item_art` with the model, as the pieces are placed.

use shared::body::Side;
use shared::combat::WeaponType;
use shared::ranged::Family;

/// One thing held, and in which hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wield {
    pub side: Side,
    pub held: Held,
}

/// What kind of thing is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// A melee weapon by its type, and whether both hands hold it.
    Weapon {
        weapon: WeaponType,
        two_handed: bool,
    },
    Shield,
    /// A bow, sling or anything else shot or thrown, by its family.
    Ranged(Family),
}
