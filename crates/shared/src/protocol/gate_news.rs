//! What a client is told of dark gates (endgame): only of broken gates near
//! enough to be drawn, and what its own character has learnt. Never which
//! gate goes dark next.

use serde::{Deserialize, Serialize};

use crate::dark_gate::GateState;
use crate::hall::GateCode;
use crate::rune::KnownRunes;

/// `ServerMessage::Gates`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GateNews {
    /// Every broken gate near the player, in place of any told before: every
    /// other gate is whole. Soon after `Welcome`, and whenever these change.
    Near(Vec<BrokenGate>),
    /// The runes the character knows and whether they have won: after
    /// `Welcome`, and when any of it changes. `learnt` is a rune just learnt, by
    /// crossing back through a gate as it recovered.
    Own {
        runes: KnownRunes,
        won: bool,
        /// Whether dark gates work for them: they have won, and so has everyone
        /// in their group.
        past: bool,
        learnt: Option<u8>,
    },
    /// The gate the player tried to go through is dark: they haven't moved.
    Dark,
    /// How the player's own relighting of a gate goes.
    Relight(RelightNews),
    /// The gate their Astrolabe is set to: on going into The Way Inn, and
    /// whenever it changes while they are in it. Only ever their own.
    Astrolabe(ChosenGate),
    /// The address they have put on it is no gate's: until `Astrolabe` again.
    NoGate(GateCode),
    /// What came of trying an address longer than a gate's.
    Beyond(BeyondNews),
    /// What they asked of it can't be done, never why. It shows what it did.
    Unmoved,
    /// They tried the inn's door with no gate on it: they haven't moved, and it
    /// is set back to the last gate (`Astrolabe`).
    ShutIn,
}

/// What comes of trying the key to what lies beyond the Hall. Never the runes,
/// nor how near they were.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BeyondNews {
    /// Something answers. It leads nowhere yet.
    Answers,
    Silent,
    /// Not tried: they have tried too often, and may again in this many action
    /// ticks.
    Resting {
        ticks: u32,
    },
}

/// The gate a character's Astrolabe is set to: they step out of the inn
/// opposite it (`hall::inn_exit`). Always one of the Hall's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChosenGate {
    /// `hall::GatePlace::number`.
    pub place: u32,
    pub state: GateState,
    /// Whether this player can go through it, as `BrokenGate::open`.
    pub open: bool,
}

/// What came of asking to relight a gate (`ClientMessage::Relight`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelightNews {
    /// Begun: done in this many action ticks unless they move or are hurt.
    Started { ticks: u32 },
    /// It came to nothing: they moved, were hurt or called it off.
    Stopped,
    /// The gate is relit, by them.
    Done,
    /// The gate isn't dark, perhaps relit by someone else meanwhile.
    NotDark,
}

/// A gate that is dark or recovering.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrokenGate {
    /// The Hall gate it is, or leads to (`hall::GatePlace::number`).
    pub place: u32,
    /// Never `Working`.
    pub state: GateState,
    /// Whether this player can go through it: always while it recovers, and
    /// a dark one if their whole group has won, though it still looks broken
    /// (owner).
    pub open: bool,
}
