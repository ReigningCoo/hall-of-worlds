//! Setting a shield on the ground or taking one up (shields plan PR 8): each
//! takes a while (`shield::PlacedShield`), told so the client can show it.

use serde::{Deserialize, Serialize};

use crate::id::Id;

/// About the player's own shield being set down or taken up
/// (`ServerMessage::Shield`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShieldNews {
    /// It has begun: setting down the shield `item` held, or (`placing`
    /// false) taking up the one standing on the ground, done in `takes`
    /// action ticks unless called off.
    Started { item: Id, placing: bool, takes: u32 },
    /// It is done.
    Done,
    /// It was called off (moving, `ClientMessage::CancelAbility`) or
    /// couldn't be done after all.
    CalledOff,
}
