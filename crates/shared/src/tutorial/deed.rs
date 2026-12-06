//! `Deed`: something a player did that a tutorial step may wait for. The
//! server raises one at the single place each is confirmed (taking from a
//! chest, a recipe read, a dish cooked, a trade settled, a spell cast...).

use serde::{Deserialize, Serialize};

use crate::mob::Occupation;

/// Something done, as a tutorial step names it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Deed {
    /// Took one thing out of the chest in their own room at the inn.
    TookFromChest,
    /// Talked to one of the inn's staff with this occupation (any of them in
    /// the player's instance: names differ between instances).
    TalkedTo(Occupation),
    /// Read a recipe scroll of this dish (its key) into their recipe book.
    ReadRecipe(String),
    /// Cooked this dish (its key).
    Cooked(String),
    /// Ate this dish (its key).
    Ate(String),
    /// Bought something in the trade window.
    Bought,
    /// Drank from a drinking vessel.
    Drank,
    /// Cast a spell: the one Garrick gave, or one of their own.
    Cast(Whose),
    /// Designed a spell and stored it in their spellbook.
    Designed,
    /// Stepped out of the inn onto the Hall of Worlds.
    ReachedHall,
    /// Went through one of the Hall's gates onto a planet.
    ThroughGate,
    /// Came back into the inn by a hidden way in.
    BackIn,
    /// Picked a herb (or foraged any plant) on a planet.
    Picked,
}

/// Whose spell was cast.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Whose {
    /// The one Garrick wrote into their spellbook (`given_spell`).
    Given,
    /// Any other: one they designed.
    Own,
}

impl Deed {
    /// Its key in `tutorial.ftl` (`inn-step-<key>`).
    pub fn key(&self) -> &'static str {
        match self {
            Self::TookFromChest => "took-from-chest",
            Self::TalkedTo(Occupation::Cook) => "talked-to-cook",
            Self::TalkedTo(Occupation::Barkeep) => "talked-to-barkeep",
            Self::TalkedTo(Occupation::Waiter) => "talked-to-waiter",
            Self::TalkedTo(Occupation::Cleaner) => "talked-to-cleaner",
            Self::TalkedTo(Occupation::Innkeeper) => "talked-to-innkeeper",
            Self::ReadRecipe(_) => "read-recipe",
            Self::Cooked(_) => "cooked",
            Self::Ate(_) => "ate",
            Self::Bought => "bought",
            Self::Drank => "drank",
            Self::Cast(Whose::Given) => "cast-given",
            Self::Cast(Whose::Own) => "cast-own",
            Self::Designed => "designed",
            Self::ReachedHall => "reached-hall",
            Self::ThroughGate => "through-gate",
            Self::BackIn => "back-in",
            Self::Picked => "picked",
        }
    }

    /// The dish it names, if any (for the step's words).
    pub fn dish(&self) -> Option<&str> {
        match self {
            Self::ReadRecipe(dish) | Self::Cooked(dish) | Self::Ate(dish) => Some(dish),
            _ => None,
        }
    }
}
