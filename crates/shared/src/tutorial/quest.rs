//! `InnQuest`: which of Garrick's quests: the tutorial's, in the chain's
//! order, and the story's, which stand beside it.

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
    /// "The Broken Gates": ask Garrick about them. No part of the chain:
    /// begun by seeing a dark gate (`TutorialBook::begin_story`), whatever
    /// else is under way.
    BrokenGates,
}

impl InnQuest {
    /// Every quest: the chain's in its order, then the story's.
    pub const ALL: [Self; 9] = [
        Self::Welcome,
        Self::Room,
        Self::Cooking,
        Self::Ale,
        Self::GivenSpell,
        Self::OwnSpell,
        Self::Hall,
        Self::Wild,
        Self::BrokenGates,
    ];

    /// The chain's quests, in order.
    pub fn chain() -> impl Iterator<Item = Self> {
        Self::ALL.into_iter().filter(|quest| !quest.is_story())
    }

    /// Whether it is the story's, beside the chain rather than in it.
    pub fn is_story(self) -> bool {
        self == Self::BrokenGates
    }

    /// The quest after this one in the chain, if any.
    pub fn next(self) -> Option<Self> {
        Self::chain().skip_while(|quest| *quest != self).nth(1)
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
            Self::BrokenGates => "broken-gates",
        }
    }

    /// Whether Garrick offers it in its turn: the chain's but for the note.
    pub fn is_offered(self) -> bool {
        self != Self::Welcome && !self.is_story()
    }
}
