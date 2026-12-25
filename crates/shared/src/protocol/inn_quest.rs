//! The Way Inn's tutorial quests in messages (`QuestAsk::Inn`,
//! `QuestNews::Inn`), beside town quests rather than inside them: their
//! giver is a mob, not a door, and a character's progress is one
//! `tutorial::TutorialBook`, not per planet. `QuestId` and its saved form
//! stay as they are; `AnyQuest` names either kind where the client shows
//! both (the talk panel, the Quest Log, the tracked quest).

use serde::{Deserialize, Serialize};

use super::quest::{Marker, QuestRefusal, QuestState};
use crate::id::Id;
use crate::inn::{RoomRefusal, RoomTiers};
use crate::mob::Occupation;
use crate::quest::QuestId;
use crate::tutorial::InnQuest;

/// A quest of either kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AnyQuest {
    Town(QuestId),
    Inn(InnQuest),
}

/// What a client asks of the tutorial.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InnAsk {
    /// Talk to one of the inn's folk (a mob by `EntityLook::id`) from within
    /// reach, in turn with the player's steps: answered with
    /// `InnNews::Talk`, or nothing if they aren't there.
    Talk { mob: Id },
    /// Take the quest Garrick offers, from within his reach.
    Accept(InnQuest),
    /// Hand in the quest under way with every step done, from within his
    /// reach.
    TurnIn(InnQuest),
    /// Give up the quest under way, wherever the player is: offered again
    /// from the start.
    Abandon(InnQuest),
    /// The character's tutorial: answered with `InnNews::Book` (also sent
    /// unasked on joining).
    Book,
    /// Follow this quest, if under way, under the minimap (in place of a
    /// town quest), or none. Answered with `InnNews::Book`.
    Track(Option<InnQuest>),
    /// Buy the own room of this tier (companions plan PR 6) from Garrick or
    /// a barkeep within reach: answered with `InnNews::Rooms`, or
    /// `InnNews::RoomRefused`.
    BuyRoom(u8),
}

/// What the server tells a client of the tutorial.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InnNews {
    /// What one of the inn's folk has for the player.
    Talk {
        mob: Id,
        occupation: Occupation,
        /// Garrick's quest on offer, under way or ready; none from the
        /// others, or once the chain is done.
        offer: Option<InnOffer>,
    },
    /// The character's tutorial as it stands, and which of its quests under
    /// way is followed.
    Book {
        entries: Vec<InnEntry>,
        tracked: Option<InnQuest>,
    },
    /// A quest of the story's has begun, by what the player saw: its entry
    /// is in the `Book` sent before this.
    Began(InnQuest),
    /// One quest changed: taken, a step moved on, handed in or given up.
    Changed(InnEntry),
    /// A quest handed in. Its reward is in the inventory sent before this.
    TurnedIn(InnQuest),
    /// Something asked couldn't be done, and why.
    Refused { quest: InnQuest, why: QuestRefusal },
    /// The marker over each of the inn's folk in the player's instance who
    /// has one (Garrick, by mob id): sent whenever it changes.
    Markers(Vec<(Id, Marker)>),
    /// Where the maps point on the player's level of the inn: the cell of
    /// each of its folk who wants them now (Garrick with a quest to offer or
    /// take back, the staff a step waits on), in sight or not, or the stairs
    /// when they are on the other floor. Sent whenever it changes, empty for
    /// none.
    Dots(Vec<(i64, i64)>),
    /// The way back to the inn while the story's quest is under way, on a
    /// planet: the nearest gate that isn't dark for the player, as a point of
    /// the world map, or as a cell of the wilderness. Sent whenever it
    /// changes, `None` for none and in the Hall, where the way in is for them
    /// to find.
    WayBack(Option<(i64, i64)>),
    /// The own rooms the character has: sent on joining and when one is
    /// bought.
    Rooms(RoomTiers),
    /// Buying a room couldn't be done, and why.
    RoomRefused { tier: u8, why: RoomRefusal },
}

/// A quest Garrick talks about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InnOffer {
    pub quest: InnQuest,
    pub state: InnOfferState,
}

/// Where Garrick's quest stands for the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InnOfferState {
    Available,
    Taken,
    Ready,
}

/// One tutorial quest as the Quest Log shows it; its steps and reward are
/// `InnQuest::chapter`'s.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InnEntry {
    pub quest: InnQuest,
    pub state: QuestState,
    /// How far along each step is.
    pub counts: Vec<u32>,
}
