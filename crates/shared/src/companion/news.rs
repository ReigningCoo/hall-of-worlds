//! What a client is told of its companions (`ServerMessage::Companion`).

use serde::{Deserialize, Serialize};

use super::{Companion, CompanionRefusal, CompanionSheet, Trained, Trick, TrickReport};
use crate::bonus::Effect;
use crate::id::Id;
use crate::mob::EntityLook;

/// One of the player's companions as told: its record, its look for a
/// picture, and whether it is with them (else kept at The Way Inn).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Owned {
    pub companion: Companion,
    pub look: EntityLook,
    pub with_you: bool,
    /// With them, but waiting in their rooms at The Way Inn while they are
    /// in the Hall or the inn (companions' home plan PR 1).
    #[serde(default)]
    pub waiting: bool,
    /// A hireling's kit (PR 12): the script that suits it and what it lacks
    /// for the others; `None` for the rest.
    pub kit: Option<super::Kit>,
}

/// A companion down the left of the screen: its look (with
/// `EntityLook::companion` saying whose it is and whether it is knocked out)
/// and the effects lying on it, as members' are shown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShownCompanion {
    pub look: EntityLook,
    pub effects: Vec<Effect>,
}

/// News of the player's own companions. Their Health and Mana come as
/// `ServerMessage::Vitals` with `who` set, as group members' do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompanionNews {
    /// Every companion the player owns: on joining, and when one joins or
    /// goes.
    All(Vec<Owned>),
    /// One of them changed (stance, script, toggles, name, morale, tricks,
    /// where it is).
    Changed(Box<Owned>),
    /// An ask was refused.
    Refused(CompanionRefusal),
    /// The companions shown down the left: the player's own with them and
    /// their group mates', in owner order (the player's first, then the
    /// group's). Whenever who, their names, effects or knocking out change;
    /// their Health and Mana come as `ServerMessage::Vitals` with `who`.
    Shown(Vec<ShownCompanion>),
    /// What came of a training session (PR 9); a learned trick also comes
    /// as `Changed`.
    Trained {
        who: Id,
        trick: Trick,
        outcome: Trained,
    },
    /// What a pet doing a trick has to tell (PR 9).
    Report { who: Id, report: TrickReport },
    /// A hireling's day's pay (PR 11): `copper` handed over, or (`paid`
    /// false) not found among the coins carried, its morale falling.
    Wage { who: Id, copper: u64, paid: bool },
    /// A hireling has left its owner's service, its morale gone (PR 11).
    Left { who: Id, name: String },
    /// Someone escorted won't leave its planet (PR 14): it stays behind,
    /// waiting by the gate its quester went through.
    StaysBehind { who: Id, name: String },
    /// Someone escorted has had enough and set off home alone: the quest
    /// has failed (PR 14).
    WentHome { who: Id, name: String },
    /// One whose Character panel is open, as it is now (companions' home
    /// plan PR 8): on `CompanionAsk::Look` and whenever it changes.
    Sheet(Box<CompanionSheet>),
    /// What a hireling is doing for its owner now (companions' home plan
    /// PR 11); `None` once it has stopped.
    Work {
        who: Id,
        doing: Option<super::Working>,
    },
    /// What came of its work.
    Worked { who: Id, worked: super::Worked },
}
