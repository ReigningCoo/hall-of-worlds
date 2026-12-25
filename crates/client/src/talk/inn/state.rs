//! The panels open on the inn's folk, and whom the player is walking up to.

use bevy::prelude::*;
use shared::id::Id;
use shared::inn::RoomTiers;
use shared::mob::Occupation;
use shared::protocol::{InnAsk, InnOffer};
use shared::spot::Spot;
use shared::tutorial::{InnQuest, TALK_CELLS};

/// A talk panel on one of the inn's folk (Garrick, the cook, a barkeep...),
/// keyed by the mob's id: `talk#<mob>/...`.
pub(in crate::talk) struct InnTalk {
    pub(in crate::talk) mob: Id,
    pub(in crate::talk) occupation: Occupation,
    /// Its document, which its panel goes with.
    pub(in crate::talk) panel: Entity,
    /// The player's cell when it opened: walking well away closes it (the
    /// folk wander, so it isn't kept by their place).
    pub(in crate::talk) opened_at: (i64, i64),
    /// Garrick's quest on offer, under way or ready, as last told.
    pub(in crate::talk) offer: Option<InnOffer>,
    /// A quest just handed in: Garrick's words on it, until Back.
    pub(in crate::talk) ended: Option<InnQuest>,
    /// What he says to something that couldn't be done.
    pub(in crate::talk) refused: Option<String>,
    /// The page shown: Talk, or Rooms on those who sell them.
    pub(in crate::talk) tab: InnTab,
    /// What they say to a room that couldn't be bought (on Rooms).
    pub(in crate::talk) rooms_refused: Option<String>,
    /// A room has just been bought from them: they say so (on Rooms).
    pub(in crate::talk) sold: bool,
    /// The panel wants writing out again.
    pub(in crate::talk) dirty: bool,
}

/// An inn panel's pages: what they say, and the rooms they sell (Garrick
/// and the barkeeps only, `shared::inn::sells_rooms`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::talk) enum InnTab {
    #[default]
    Talk,
    Rooms,
}

impl InnTab {
    /// The tab bar's option at `index`: Talk, then Rooms.
    pub(in crate::talk) fn at(index: usize) -> Self {
        match index {
            1 => Self::Rooms,
            _ => Self::Talk,
        }
    }

    /// Its option's words, the tab bar's `value`.
    pub(in crate::talk) fn value(self) -> &'static str {
        match self {
            Self::Talk => "Talk",
            Self::Rooms => "Rooms",
        }
    }
}

/// The own rooms the character has at The Way Inn, as last told
/// (`InnNews::Rooms`, companions plan PR 6): `None` until then.
#[derive(Resource, Default)]
pub(in crate::talk) struct RoomsHad(pub(in crate::talk) Option<RoomTiers>);

/// The inn's folk's panels open, in the order they were opened.
#[derive(Resource, Default)]
pub(in crate::talk) struct InnTalks(pub(in crate::talk) Vec<InnTalk>);

impl InnTalks {
    pub(in crate::talk) fn of(&mut self, mob: Id) -> Option<&mut InnTalk> {
        self.0.iter_mut().find(|talk| talk.mob == mob)
    }
}

/// The one of the folk the player is walking up to and what to ask them once
/// within reach (asked a frame later, once the last stretch walked has gone
/// to the server).
#[derive(Resource, Default)]
pub(in crate::talk) struct Asking(pub(in crate::talk) Option<Pending>);

/// Asks waiting on coming within reach of `mob`.
pub(in crate::talk) struct Pending {
    pub(in crate::talk) mob: Id,
    /// The `player::Approach` walking there.
    pub(in crate::talk) walk: u32,
    pub(in crate::talk) reached: bool,
    pub(in crate::talk) asks: Vec<InnAsk>,
}

/// Whether the player at `from` is near enough to talk to someone at `to`:
/// within `TALK_CELLS` cells any way (the server allows a step more).
pub(in crate::talk) fn near_folk(from: Spot, to: Spot) -> bool {
    let ((x, y), (tx, ty)) = (from.cell(), to.cell());
    (x - tx).abs().max((y - ty).abs()) <= TALK_CELLS
}

/// How near the player walks before asking, in units between middles: well
/// inside `TALK_CELLS`, as the folk move about.
pub(in crate::talk) const APPROACH: u64 = shared::spot::CELL_SPAN as u64 * 3 / 2;

#[cfg(test)]
mod tests;
