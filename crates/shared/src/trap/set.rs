//! `SetTrap`: a trap or trigger set in the world, and what it is like now.
//! Kept by the server, never sent until known (PRs 3 to 5).

use serde::{Deserialize, Serialize};

use super::{Links, Mount, Puzzle, Safe, Safety, TrapPiece};
use crate::coating::Coating;
use crate::id::Id;
use crate::item::{Item, Quality};

/// Where a set trap is: a cell of a level (a wall trap's cell is the one in
/// front it is set off from, `wall` the wall cell it shoots from), or a door
/// or chest in a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TrapAt {
    Cell { x: i32, y: i32 },
    Wall { x: i32, y: i32, wall: (i32, i32) },
    Door { x: i32, y: i32 },
    Chest { x: i32, y: i32 },
}

impl TrapAt {
    /// The cell it is in (or set off from).
    pub const fn cell(self) -> (i32, i32) {
        match self {
            Self::Cell { x, y } | Self::Wall { x, y, .. } => (x, y),
            Self::Door { x, y } | Self::Chest { x, y } => (x, y),
        }
    }

    pub const fn mount(self) -> Mount {
        match self {
            Self::Cell { .. } => Mount::Ground,
            Self::Wall { .. } => Mount::Wall,
            Self::Door { .. } => Mount::Door,
            Self::Chest { .. } => Mount::Chest,
        }
    }
}

/// Who set it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Setter {
    /// Placed with its site by the generators; its denizens know it.
    Site,
    /// Set by a character (this id): it catches only mobs and animals.
    Character(Id),
}

/// A set trap or trigger.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetTrap {
    pub id: Id,
    pub piece: TrapPiece,
    pub at: TrapAt,
    /// Its own quality, or the setter's work (Traps › Setting).
    pub quality: Quality,
    /// A poison on spikes, caltrops, jaws or a needle (`Device::coatable`).
    pub coating: Option<Coating>,
    /// Hidden from anyone who hasn't found it; seen by all in sight once not.
    pub hidden: bool,
    /// Spent until set again (`Reset::Spent`), or out of arrows.
    pub spent: bool,
    /// An arrow trap's arrows left.
    pub arrows: u8,
    /// Those arrows themselves, the next first, if a character loaded it
    /// (`SetTrap::load`); empty for a site's, and in older saves.
    #[serde(default)]
    pub loaded: Vec<Item>,
    pub setter: Setter,
    pub links: Links,
    pub safety: Option<Safety>,
    pub safe: Safe,
    /// When a character's trap goes, in real seconds since 1970
    /// (`OWN_TRAP_SECONDS` after setting); a site's never do. None in older
    /// saves.
    #[serde(default)]
    pub expires: Option<u64>,
    /// The setter's Survival › Hunting › Trapping when they set it, in
    /// percent (snare hunting, PR 10); 0 for a site's and in older saves.
    #[serde(default)]
    pub trapping: u8,
    /// A puzzle safety's parts (`SafetyKind::Puzzle`); none in older saves.
    #[serde(default)]
    pub puzzle: Option<Puzzle>,
}

impl SetTrap {
    /// A trap freshly set: ready, hidden as its device starts, unlinked,
    /// unsafe, with no poison and no arrows.
    pub fn new(id: Id, piece: TrapPiece, at: TrapAt, quality: Quality, setter: Setter) -> Self {
        let hidden = match piece {
            TrapPiece::Device(device) => device.starts_hidden(),
            TrapPiece::Trigger(_) => true,
        };
        Self {
            id,
            piece,
            at,
            quality,
            coating: None,
            hidden,
            spent: false,
            arrows: 0,
            loaded: Vec::new(),
            setter,
            links: Links::default(),
            safety: None,
            safe: Safe::Armed,
            expires: None,
            trapping: 0,
            puzzle: None,
        }
    }

    /// Whether it can catch players: only traps the site placed, never one a
    /// character set (other players are never harmed).
    pub const fn catches_players(&self) -> bool {
        matches!(self.setter, Setter::Site)
    }

    /// Whether it can go off at `now_ms`: not spent, not made safe. A sky
    /// safety is the rules' to work out.
    pub const fn is_ready(&self, now_ms: u64) -> bool {
        !self.spent && !self.safe.is_safe(now_ms)
    }
}
