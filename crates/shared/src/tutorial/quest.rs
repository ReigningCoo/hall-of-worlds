//! `InnQuest`: which of the tutorial's quests, in the chain's order.

use serde::{Deserialize, Serialize};

/// One of Garrick's quests. Saves and messages keep it by its place, so new
/// ones go at the end (`next` decides the order players meet them in).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum InnQuest {
    /// The note Garrick gives in the new character's room
    /// (`protocol::Tutorial::WayInn`): read, never offered or handed in.
    Welcome,
    /// "A Room of Your Own": take the things out of the room's chest.
    Room,
    /// "Something to Eat": a cook's eggs boiled at the Range and eaten.
    Cooking,
    /// "A Drink at the Bar": ale bought from a barkeep and drunk.
    Ale,
    /// "A Little Light": Garrick's Light spell cast.
    GivenSpell,
    /// "A Spell of Your Own": a spell designed, saved and cast.
    OwnSpell,
    /// "Out into the Hall": through a gate and back by the hidden way in.
    Hall,
    /// "Into the Wild": a plant picked on a planet.
    Wild,
}

impl InnQuest {
    /// Every quest, in the chain's order.
    pub const ALL: [Self; 8] = [
        Self::Welcome,
        Self::Room,
        Self::Cooking,
        Self::Ale,
        Self::GivenSpell,
        Self::OwnSpell,
        Self::Hall,
        Self::Wild,
    ];

    /// The quest after this one, if any.
    pub fn next(self) -> Option<Self> {
        let at = Self::ALL.iter().position(|quest| *quest == self)?;
        Self::ALL.get(at + 1).copied()
    }

    /// Its key in `tutorial.ftl` (`inn-quest-<key>-title` and so on).
    pub fn key(self) -> &'static str {
        match self {
            Self::Welcome => "welcome",
            Self::Room => "room",
            Self::Cooking => "cooking",
            Self::Ale => "ale",
            Self::GivenSpell => "given-spell",
            Self::OwnSpell => "own-spell",
            Self::Hall => "hall",
            Self::Wild => "wild",
        }
    }

    /// Whether Garrick offers it and takes it back: every one but the note.
    pub fn is_offered(self) -> bool {
        self != Self::Welcome
    }
}
