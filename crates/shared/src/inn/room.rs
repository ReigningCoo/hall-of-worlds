//! The inn's rooms: what each is for, where it is and its door.

use crate::dungeon::RoomId;
use crate::site::Rect;

/// The tier of the largest bedrooms, at the corners furthest from the
/// stairs. Tiers count up from 1 beside the stairs.
pub const CORNER_TIER: u8 = 4;
/// The tier of own room every character has: the smallest. Larger ones are
/// bought (`RoomTiers`); their doors stay locked to everyone else.
pub const OPEN_TIER: u8 = 1;

/// What a room of the inn is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RoomKind {
    /// Inside the entrance door, 3 × 3, opening into the main room through
    /// an archway.
    Foyer,
    /// The main room, the bar and what is behind it included (the bar fills
    /// vessels from what is stored in its own room).
    Main,
    /// A room off the main room's left side, closed by a door.
    PrivateRoom,
    /// An open booth along the main room's right side, the private rooms'
    /// size.
    Booth,
    Kitchen,
    Brewing,
    Ageing,
    /// Behind the kitchen, locked, seen through its windows: never entered.
    Treasury,
    /// Upstairs' corridors (an H).
    Corridor,
    /// A bedroom upstairs, by tier: 1 beside the stairs, larger further out,
    /// `CORNER_TIER` the largest. Locked for now: only `OwnRoom`s are used.
    Bedroom {
        tier: u8,
    },
    /// A player's own room upstairs: one door a tier, and everyone who goes
    /// through it has their own copy of the room at the same time, with
    /// their own chest and wardrobe (The Way Inn plan, PR 4). `OPEN_TIER`'s
    /// is everyone's; the larger are bought (`RoomTiers`).
    OwnRoom {
        tier: u8,
    },
    /// One of the two large rooms upstairs in the middle (north of the
    /// crossbar, and a smaller one south of it), its corridor from the
    /// crossbar included: always locked and empty, kept for later use. Not
    /// public, so nothing in it is cleared; nobody's own room.
    Spare,
    /// The lower floor's common room, which its stairs come down into, with
    /// its archway into the corridor.
    CommonRoom,
    /// Beds for the cleaners, on the lower floor.
    Bunkroom,
    /// Crates, sacks and barrels, on the lower floor.
    Store,
    WashRoom,
    Linen,
    /// A room of one of the staff's own, on the lower floor. None of them is
    /// ever seen in it.
    StaffRoom(StaffRoom),
    /// The large room in the middle of the lower floor, where the circle of
    /// runes is to be, its way in through the thick wall included. Bare, and
    /// with no light of its own.
    Circle,
}

/// Whose a staff room is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StaffRoom {
    Cook,
    Waiter,
    Barkeep,
    Garrick,
    /// Nobody's yet: made up and empty.
    Nobody,
}

impl RoomKind {
    /// Whether everyone in an instance shares it: all but bedrooms, players'
    /// own rooms among them, and the spare rooms (a private room downstairs
    /// is shared by whoever is in it). Things left lying in these are
    /// cleared after a while.
    pub fn is_public(self) -> bool {
        !matches!(
            self,
            Self::Bedroom { .. } | Self::OwnRoom { .. } | Self::Spare
        )
    }
}

/// One room of the inn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InnRoom {
    /// Its id on its level (`Level::room`).
    pub id: RoomId,
    pub kind: RoomKind,
    /// Its floor's cells, as rectangles that don't overlap.
    pub rects: Vec<Rect>,
    /// Its own door, if it has one (private rooms, bedrooms, the treasury).
    pub door: Option<(i64, i64)>,
}

impl InnRoom {
    /// Whether `(x, y)` is one of its floor's cells.
    pub fn contains(&self, x: i64, y: i64) -> bool {
        self.rects.iter().any(|rect| rect.contains(x, y))
    }

    /// How many floor cells it has.
    pub fn area(&self) -> i64 {
        self.rects.iter().map(|rect| rect.width * rect.height).sum()
    }
}
