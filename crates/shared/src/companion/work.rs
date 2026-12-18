//! Asking a hireling to work at a craft (companions' home plan PR 11): the
//! owner picks it as the Worker on a craft panel and starts as they would
//! themselves. The hireling works with what it carries, what lies in reach
//! of it, the bench or hearth it is sent to and its own skill sheet; with
//! its owner on their level it walks there first, and kept or waiting at
//! The Way Inn it works where it is, on its owner's playtime. Each craft is
//! a `Task`: Cooking and Repair here, the other crafts later (PR 12).

use serde::{Deserialize, Serialize};

use crate::ability::Ability;
use crate::cooking::Recipe;
use crate::id::Id;
use crate::protocol::Cooked;

/// A piece of work asked of a hireling.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Work {
    /// A cell of what to work at (a bench, hearth, fireplace or campfire) on
    /// its owner's level: it walks beside it and faces it first. `None`
    /// works where it stands.
    pub at: Option<(i64, i64)>,
    pub task: Task,
}

/// What a hireling is asked to do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    /// Cook the recipe the owner shows, filled from what it carries (and the
    /// hearth's storage), `count` times; with `culture`, a yeast it carries
    /// goes into what ferments.
    Cook {
        recipe: Recipe,
        count: u32,
        culture: bool,
    },
    /// Repair or clean `item`: one of its own things, or one its owner
    /// carries (handed back mended); `None` its own worst, as it would at
    /// the inn.
    Repair { item: Option<Id> },
}

impl Task {
    /// The ability it is done as (its animation, the panel it belongs to).
    pub fn ability(&self) -> Ability {
        match self {
            Self::Cook { .. } => Ability::Cook,
            Self::Repair { .. } => Ability::Repair,
        }
    }
}

/// What a hireling is doing for its owner, as told (`CompanionNews::Work`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Working {
    /// On its way to where it works.
    Going(Ability),
    /// Working a run of `seconds`, with `left` more runs after it.
    At {
        ability: Ability,
        seconds: u32,
        left: u32,
    },
}

/// What came of a hireling's work (`CompanionNews::Worked`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Worked {
    /// One run of cooking.
    Cooked(Cooked),
    /// A thing mended to `now` (hundredths of a percent); `yours` if it was
    /// its owner's, handed back.
    Repaired { item: Id, now: u16, yours: bool },
    /// It stopped before finishing, and why.
    Stopped(WorkStop),
    /// Every run is done.
    Done(Ability),
}

/// Why a hireling stopped working.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkStop {
    /// Its owner called it off.
    Asked,
    /// It couldn't get to where it was sent.
    CantGetThere,
    /// What it works with is gone (ingredients, tools, the hearth's heat).
    RanOut,
    /// It went elsewhere (its owner left the level, or it was knocked out).
    Gone,
}

impl WorkStop {
    /// Its message in `companion.ftl`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Asked => "companion-work-stopped",
            Self::CantGetThere => "companion-work-cant-get-there",
            Self::RanOut => "companion-work-ran-out",
            Self::Gone => "companion-work-gone",
        }
    }
}
