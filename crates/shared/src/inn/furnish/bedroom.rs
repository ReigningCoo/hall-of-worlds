//! Upstairs' bedrooms, own rooms and the rest alike (The Way Inn plan, PR 4
//! for own rooms, PR 5 for the rest), furnished by their tier: beds, one a
//! hireling kept (2 in a Simple Room, one more each tier up: owner,
//! 2026-12-18), chests and a wardrobe. Every room of a tier is one size, so
//! each tier has one layout (`layout.rs`), written as if the door were in
//! the north wall and turned to where the room's door is. Nothing stands in
//! front of the door, every bed has a free cell beside it of its own for a
//! kept hireling, and the floor left keeps a way to every piece.

pub(super) mod layout;

use super::super::{InnRoom, RoomKind};
use super::OAK;
use crate::door::Side;
use crate::furnishings::against_wall;
use crate::furniture::Piece;
use crate::site::Rect;
use layout::{Placed, Wall, layout};

/// Every bedroom's and own room's pieces among `rooms`.
pub(super) fn pieces(rooms: &[InnRoom]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for room in rooms {
        let (RoomKind::Bedroom { tier } | RoomKind::OwnRoom { tier }) = room.kind else {
            continue;
        };
        let (Some(&rect), Some(door)) = (room.rects.first(), room.door) else {
            continue;
        };
        pieces.extend(bedroom(tier, rect, door));
    }
    pieces
}

/// The room seen from its door: where a cell `across` along the door's wall
/// (from its north or west end) and `deep` in from it is, and which wall
/// each of its own walls is.
pub(super) struct Frame {
    rect: Rect,
    door: Side,
}

impl Frame {
    pub(super) fn of(rect: Rect, door: (i64, i64)) -> Self {
        let (x1, y1) = (rect.x + rect.width - 1, rect.y + rect.height - 1);
        let door = match door {
            (_, y) if y < rect.y => Side::North,
            (_, y) if y > y1 => Side::South,
            (x, _) if x < rect.x => Side::West,
            (x, _) if x > x1 => Side::East,
            _ => unreachable!("a door in the room's own wall"),
        };
        Self { rect, door }
    }

    pub(super) fn cell(&self, (across, deep): (i64, i64)) -> (i64, i64) {
        let Rect {
            x,
            y,
            width,
            height,
            ..
        } = self.rect;
        match self.door {
            Side::North => (x + across, y + deep),
            Side::South => (x + across, y + height - 1 - deep),
            Side::West => (x + deep, y + across),
            Side::East => (x + width - 1 - deep, y + across),
        }
    }

    pub(super) fn wall(&self, wall: Wall) -> Side {
        let crosswise = matches!(self.door, Side::North | Side::South);
        match wall {
            Wall::Far => self.door.opposite(),
            Wall::Start if crosswise => Side::West,
            Wall::End if crosswise => Side::East,
            Wall::Start => Side::North,
            Wall::End => Side::South,
        }
    }

    /// The piece of a layout, against its wall.
    pub(super) fn piece(&self, one: &Placed) -> Piece {
        let (a, b) = (self.cell(one.from), self.cell(one.to));
        let at = (a.0.min(b.0), a.1.min(b.1));
        against_wall(one.furniture, at, one.size(), self.wall(one.wall), OAK)
    }
}

/// A tier `tier` bedroom's pieces, beds first: its floor `rect`, its door
/// `door`.
pub(in crate::inn) fn bedroom(tier: u8, rect: Rect, door: (i64, i64)) -> Vec<Piece> {
    let frame = Frame::of(rect, door);
    (layout(tier).iter()).map(|one| frame.piece(one)).collect()
}

#[cfg(test)]
mod tests;
