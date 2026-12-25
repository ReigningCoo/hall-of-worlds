//! What the player's Astrolabe shows (`crate::astrolabe` keeps and draws it).

use bevy::prelude::*;
use shared::hall::{GateCode, GatePlace};
use shared::protocol::{ChosenGate, LevelKind};
use shared::spot::Spot;

use crate::common::CurrentDungeon;

/// The address on the player's own Astrolabe: nobody else's is ever known.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Astrolabe {
    /// The runes along it; `None` until the server has said.
    pub code: Option<GateCode>,
    /// The gate they are the address of, as the server says it is now; `None`
    /// for runes that are no gate's.
    pub gate: Option<ChosenGate>,
    /// Something beyond the Hall answers what was dialled on it, until anything
    /// else is done with it.
    pub answers: bool,
}

/// The Astrolabe was clicked or tapped, or its key pressed: its panel opens, or
/// the player walks up to it first.
#[derive(Message, Clone, Copy, Debug)]
pub struct UseAstrolabe;

impl Astrolabe {
    /// Whether someone at `at` on the level shown is at the Astrolabe, as the
    /// server checks (`shared::astrolabe::in_reach`).
    pub fn in_reach(dungeon: &CurrentDungeon, at: Spot) -> bool {
        let inn = (dungeon.info.as_ref()).filter(|info| info.kind == LevelKind::Inn);
        inn.is_some_and(|info| shared::astrolabe::in_reach(info.index, at))
    }

    /// Set to a gate.
    pub fn at(gate: ChosenGate) -> Self {
        Self {
            code: Some(GatePlace::from_number(gate.place).code()),
            gate: Some(gate),
            answers: false,
        }
    }
}
