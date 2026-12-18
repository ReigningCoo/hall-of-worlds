//! Asking a hireling to work at a craft (companions' home plan PR 11): the
//! owner picks it as the Worker on a craft panel and starts as they would
//! themselves. The hireling works with what it carries, what lies in reach
//! of it, the bench or hearth it is sent to and its own skill sheet; with
//! its owner on their level it walks there first, and kept or waiting at
//! The Way Inn it works where it is, on its owner's playtime. Each craft is
//! a `Task`: Cooking and Repair (PR 11); Woodwork, Smithing, Leatherwork
//! and Tailoring (PR 12a), each the order the owner would send for
//! themselves, the items it names stood in for by the hireling's own
//! (`stand_in`).

use serde::{Deserialize, Serialize};

use crate::ability::Ability;
use crate::cooking::Recipe;
use crate::id::Id;
use crate::leatherwork::LeatherworkOrder;
use crate::protocol::{Cooked, Leathered, Smithed, Tailored, Woodworked};
use crate::smithing::SmithingOrder;
use crate::tailoring::TailoringOrder;
use crate::woodwork::WoodworkOrder;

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
    /// The order the owner would send to woodwork themselves, run `count`
    /// times with the hireling's stand-ins for what it names.
    Woodwork(Box<WoodworkOrder>),
    /// Smithing, as `Woodwork`.
    Smith(Box<SmithingOrder>),
    /// Leatherwork, tanning too, as `Woodwork`.
    Leatherwork(Box<LeatherworkOrder>),
    /// Tailoring, as `Woodwork`.
    Tailor(Box<TailoringOrder>),
}

impl Task {
    /// The ability it is done as (its animation, the panel it belongs to).
    pub fn ability(&self) -> Ability {
        match self {
            Self::Cook { .. } => Ability::Cook,
            Self::Repair { .. } => Ability::Repair,
            Self::Woodwork(_) => Ability::Woodwork,
            Self::Smith(_) => Ability::Smith,
            Self::Leatherwork(_) => Ability::Leatherwork,
            Self::Tailor(_) => Ability::Tailor,
        }
    }

    /// How many runs it asks for (Repair one), before any limit.
    pub fn runs(&self) -> u32 {
        match self {
            Self::Cook { count, .. } => *count,
            Self::Repair { .. } => 1,
            Self::Woodwork(order) => order.count,
            Self::Smith(order) => order.count,
            Self::Leatherwork(order) => order.count,
            Self::Tailor(order) => order.count,
        }
    }

    /// The cell of the bench it asks for, if its order names one.
    pub fn bench(&self) -> Option<(i64, i64)> {
        match self {
            Self::Woodwork(order) => order.bench,
            Self::Smith(order) => order.bench,
            Self::Leatherwork(order) => order.bench,
            Self::Tailor(order) => order.bench,
            Self::Cook { .. } | Self::Repair { .. } => None,
        }
    }

    /// Its order's bench forgotten: worked with what is carried (a hireling
    /// away at the inn).
    pub fn forget_bench(&mut self) {
        match self {
            Self::Woodwork(order) => order.bench = None,
            Self::Smith(order) => order.bench = None,
            Self::Leatherwork(order) => order.bench = None,
            Self::Tailor(order) => order.bench = None,
            Self::Cook { .. } | Self::Repair { .. } => {}
        }
    }

    /// The items its order names (none for Cook and Repair), for the
    /// owner's patterns (`stand_in`).
    pub fn named(&self) -> Vec<Id> {
        use super::stand_in::NamesItems;
        fn ids(names: Vec<&mut Id>) -> Vec<Id> {
            names.into_iter().map(|id| *id).collect()
        }
        match self.clone() {
            Self::Woodwork(mut order) => ids(order.names_mut()),
            Self::Smith(mut order) => ids(order.names_mut()),
            Self::Leatherwork(mut order) => ids(order.names_mut()),
            Self::Tailor(mut order) => ids(order.names_mut()),
            Self::Cook { .. } | Self::Repair { .. } => Vec::new(),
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
    /// One run of woodwork.
    Woodworked(Woodworked),
    /// One run of smithing.
    Smithed(Smithed),
    /// One run of leatherwork (a hide into the Vat too).
    Leathered(Leathered),
    /// One run of tailoring.
    Tailored(Tailored),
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
