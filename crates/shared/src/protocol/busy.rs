//! Something a player is busy at that is no ability (animation plan PR 6):
//! picking, butchering, eating, drinking, setting something down, picking
//! something up off the ground. The server
//! tells the player (`ServerMessage::Busy` with `None`) and everyone who sees
//! them (with their id), so every client can act it out.

use serde::{Deserialize, Serialize};

/// What someone is busy at, outside abilities (those come as `AbilityStarted`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Busy {
    /// Picking a herb, fruit, vegetable or mushroom.
    Pick,
    /// Taking a part from a corpse.
    Butcher,
    /// Eating, or rubbing on an ointment.
    Eat,
    /// Drinking a potion or from a vessel or bottle.
    Drink,
    /// Putting furniture down or taking it up, or a shield.
    SetDown,
    /// Taking something off the ground: a quick crouch, the taking itself
    /// done at once.
    PickUp,
    /// Relighting a dark gate.
    Relight,
    /// A companion working at a craft for its owner (companions' home plan
    /// PR 11): acted out as that ability is.
    Work(crate::ability::Ability),
}

impl Busy {
    /// Action ticks a pick-up's crouch is told as (a second).
    pub const PICK_UP_TICKS: u32 = 20;
}
