//! Dark gates as the server tells them (`ServerMessage::Gates`; `hall_view`
//! keeps these): the broken ones near, and what the character has learnt.

mod astrolabe;
mod dark_gate_here;

use bevy::prelude::*;
use shared::protocol::BrokenGate;
use shared::rune::KnownRunes;
use std::collections::BTreeMap;

pub use astrolabe::{Astrolabe, UseAstrolabe};
pub use dark_gate_here::DarkGateHere;

/// Every gate near the player that is dark or recovering, by the Hall gate it
/// is or leads to (`GatePlace::number`): any other near is whole.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct BrokenGates(pub BTreeMap<u32, BrokenGate>);

/// The runes the player's character knows, and whether they have won.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnEndgame {
    pub runes: KnownRunes,
    pub won: bool,
    /// Whether dark gates work for them: a group with someone who hasn't won
    /// holds them back.
    pub past: bool,
}
