//! The Way Inn: the inn off the Hall of Worlds where travellers meet, the
//! starting place for new players. Like the Hall it is made by no generator:
//! its three floors are fixed shapes written in code, the same for everyone, on
//! every world. It stands in the void with no windows out; you always come in
//! through its one entrance door, from the Hall's hidden way-ins
//! (`hall::inn_way`).
//!
//! The ground floor: a foyer inside the entrance, the main room with private
//! rooms down its left side and open booths down its right, a staircase up in
//! its middle and the bar across its back, storage behind the bar, the
//! kitchen (with the treasury behind it) through a door at the back's left
//! end and the brewing and ageing rooms through one at its right. Upstairs:
//! corridors in an H, the stairs arriving in the middle of its crossbar, and
//! bedrooms on every side, small near the stairs and larger further out.
//! Below, down stairs in the kitchen's corner: the staff's quarters and,
//! in their middle, the room of the circle (`lower.rs`).
//!
//! Its shapes (cells, rooms, doors, stairs), then its furniture and decor
//! placed in code from fixed places (`spots`, `furnish`). See
//! `docs/context/shared/inn.md` and `docs/context/design/way-inn.md`.

mod builder;
mod furnish;
mod ground;
mod keeping;
mod lower;
mod mess;
mod own_bed;
mod own_room;
mod placing;
mod posts;
mod room;
mod seats;
mod site;
pub mod spots;
mod tiers;
mod upstairs;
mod welcome;

pub use furnish::astrolabe;
pub use keeping::{KeptSpots, own_furniture, waiting_spots};
pub use mess::{MessKind, MessMark};
pub use own_bed::{own_bed_by, waking_cell};
pub use own_room::{OwnRoom, own_room_at, own_room_door, own_rooms};
pub use placing::{PlaceRefused, may_place};
pub use posts::{Post, StaffPosts, staff_posts};
pub use room::{CORNER_TIER, InnRoom, OPEN_TIER, RoomKind, StaffRoom};
pub use seats::{Seat, seats};
pub use site::{KIND, is_way_out, look_only, site};
pub use tiers::{RoomRefusal, RoomTiers, room_name_id, room_price, sells_rooms, tiers_for_sale};
pub use welcome::{Welcome, inside_door, welcome};

use crate::site::{Exit, SiteLevel, Stairs, StairsDirection};

/// The inn's floors: the ground floor, `0`, upstairs, `1`, and last, as any
/// building's basement is, the lower floor, `2`.
pub const FLOORS: u32 = 3;
/// The ground floor's index, entered from the Hall.
pub const GROUND: u32 = 0;
/// Upstairs' index.
pub const UPSTAIRS: u32 = 1;
/// The lower floor's index: under the ground floor. Each group has its own
/// copy (the server's `sites/inn/lower.rs`).
pub const LOWER: u32 = 2;
/// Its width east to west in cells (`x` from `0`), walls included; all
/// floors are the same.
pub const WIDTH: i64 = 41;
/// Its depth north to south in cells (`y` from `0`, the back), walls
/// included. The entrance is in the south wall.
pub const DEPTH: i64 = 50;

/// Floor `index` (`GROUND`, `UPSTAIRS` or `LOWER`) as a site's level, or
/// `None` past them: its cells and rooms, its doors closed (the treasury's, the
/// bedrooms' and the own rooms' above `OPEN_TIER` locked), its furniture
/// and decor (`furnish`), the stairs between the floors, and on the ground floor where you arrive
/// (inside the entrance door).
pub fn level(index: u32) -> Option<SiteLevel> {
    use StairsDirection::{Down, Up};
    let (mut built, stairs, entrance) = match index {
        GROUND => (
            ground::build(),
            vec![
                stairs(spots::STAIRS, Up, UPSTAIRS),
                stairs(spots::STAIR_DOWN, Down, LOWER),
            ],
            Some(spots::ARRIVAL),
        ),
        UPSTAIRS => (
            upstairs::build(),
            vec![stairs(spots::STAIRS, Down, GROUND)],
            None,
        ),
        LOWER => (
            lower::build(),
            vec![stairs(spots::STAIR_DOWN, Up, GROUND)],
            None,
        ),
        _ => return None,
    };
    furnish::furnish(&mut built.level, index, &built.rooms);
    Some(SiteLevel {
        level: built.level,
        stairs,
        entrance,
        buildings: Vec::new(),
        fields: Vec::new(),
        walls: Vec::new(),
    })
}

/// Stairs at a cell to floor `to`.
fn stairs((x, y): (i64, i64), direction: StairsDirection, to: u32) -> Stairs {
    Stairs {
        x,
        y,
        direction,
        to: Exit::Level(to),
    }
}

/// Floor `index`'s rooms, in the order their ids were given (empty past the
/// last).
pub fn rooms(index: u32) -> Vec<InnRoom> {
    match index {
        GROUND => ground::build().rooms,
        UPSTAIRS => upstairs::build().rooms,
        LOWER => lower::build().rooms,
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod placing_tests;
#[cfg(test)]
mod tests;
