//! Site levels as the server sends them: what a level is, then its cells in
//! 8×8 chunks, only as the player comes to see them (or is about to).

use serde::{Deserialize, Serialize};

use crate::door::DoorLook;
use crate::dungeon::Cell;
use crate::furniture::Piece;
use crate::poi::PoiKind;
use crate::site::{StairsDirection, StairsStyle};

/// Level chunks are this many cells on a side: 64 cells, one bit each of a
/// `u64` mask.
pub const LEVEL_CHUNK_SIZE: i64 = 8;

/// How close (each way, in world map grid points) the player must be to a
/// poi to enter it.
pub const ENTER_REACH: i64 = 2;

/// The chunk a cell is in, and its bit in that chunk's mask.
pub fn level_chunk(x: i64, y: i64) -> ((i64, i64), u32) {
    let chunk = (
        x.div_euclid(LEVEL_CHUNK_SIZE),
        y.div_euclid(LEVEL_CHUNK_SIZE),
    );
    let bit = y.rem_euclid(LEVEL_CHUNK_SIZE) * LEVEL_CHUNK_SIZE + x.rem_euclid(LEVEL_CHUNK_SIZE);
    (chunk, bit as u32)
}

/// What kind of place a level is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LevelKind {
    /// A site behind a world map poi of this kind.
    Poi(PoiKind),
    /// The Hall of Worlds (`shared::hall`): never sent, the client makes it.
    /// Its `x` count from `origin` (`ServerMessage::EnterHall`).
    Hall { origin: i64 },
    /// The wilderness (`shared::wilderness`): its level a window round the
    /// player (`ServerMessage::WildernessWindow`), in its own cells, `x`
    /// wrapping at its width.
    Wilderness,
    /// The Way Inn (`shared::inn`): a site of its own, behind no poi, drawn
    /// as `inn::KIND`'s.
    Inn,
}

impl LevelKind {
    /// The poi it is behind, if any.
    pub fn poi(self) -> Option<PoiKind> {
        match self {
            Self::Poi(kind) => Some(kind),
            Self::Hall { .. } | Self::Wilderness | Self::Inn => None,
        }
    }

    pub fn is_town(self) -> bool {
        self.poi().is_some_and(PoiKind::is_town)
    }
}

/// What a player is told on arriving on a site level: everything except its
/// cells, which follow as `LevelChunk`s.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LevelInfo {
    /// The kind of place (for its look and name).
    pub kind: LevelKind,
    /// Whether it is a ruined building (for its name).
    pub ruined: bool,
    /// Whether its levels are a building's floors (going up) rather than a
    /// cave's depths.
    pub building: bool,
    /// Which level this is, of how many.
    pub index: u32,
    pub levels: u32,
    /// Whether the site's last level is a basement.
    pub basement: bool,
    /// The level's rectangle: `(min_x, min_y, width, height)`.
    pub bounds: (i64, i64, i64, i64),
    /// Where the player arrives, in units (`Spot`).
    pub arrival: crate::spot::Spot,
    /// Whether they have just come into the site (or back to it, on joining)
    /// rather than taken its stairs: what a client kept of its other levels
    /// is out of date, and `RememberedLevel`s follow.
    pub entering_site: bool,
    /// What the place is called, if it has a name of its own: a town's,
    /// castle's or fort's (`place_name`), worked out by the server, which keeps
    /// the seed. The same on every level, and kept by a ruin.
    pub place_name: Option<String>,
    /// The kind of ground it has (`relief`): what its heights are made from.
    #[serde(default)]
    pub ground: crate::relief::LevelGround,
}

impl LevelInfo {
    /// How high level `index` of this site is: its index, but -1 for a basement.
    pub fn storey(&self, index: u32) -> i32 {
        if self.basement && index + 1 == self.levels {
            -1
        } else {
            index as i32
        }
    }
}

/// What the player remembers of another level of the site they are on, for
/// the maps. Only what they have seen, and the neighbours that shape it: all
/// of it on coming into the site, then what they see of it from where they
/// are (`floor_sight`), added to what the client has.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RememberedLevel {
    /// Which level it is.
    pub index: u32,
    /// Its rectangle: `(min_x, min_y, width, height)`.
    pub bounds: (i64, i64, i64, i64),
    pub chunks: Vec<LevelChunk>,
    /// The walls round the site on it (`crate::site::WallLook`, a walled
    /// fort's or castle's ground floor's), drawn with their ramparts from
    /// other floors.
    pub walls: Vec<crate::site::WallLook>,
}

/// Some cells of one chunk of the current level.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LevelChunk {
    /// Which chunk (cell `x, y` is in chunk `x / 8, y / 8`, rounding down).
    pub chunk: (i64, i64),
    /// Which of its cells are included: bit `row × 8 + column`.
    pub mask: u64,
    /// Those cells, in bit order. What the player would see: a secret door
    /// is a wall, unless they have truesight.
    pub cells: Vec<Cell>,
    /// Stairs on those cells.
    pub stairs: Vec<SeenStairs>,
    /// The doors among those cells, as the player sees them now (or saw them
    /// last, if `remembered`). A secret door only once found.
    pub doors: Vec<DoorLook>,
    /// The furniture covering any of those cells (all of each piece, so a
    /// piece may come in more than one chunk).
    pub furniture: Vec<Piece>,
    /// The decor sent with any of those cells (`dungeon::Level::decor_at`),
    /// all of each, so a piece may come in more than one chunk.
    pub decor: Vec<crate::decor::Decor>,
    /// The herb patches on those cells: the client works out how grown each
    /// is by the clock (`HerbPatch::stage`).
    pub herbs: Vec<SeenHerb>,
    /// The fruit plants on those cells, grown by the clock as herbs are
    /// (`FruitPlant::stage`).
    pub fruit: Vec<SeenFruit>,
    /// The vegetable plants on those cells, grown by the clock as herbs are
    /// (`VegetablePlant::stage`).
    pub vegetables: Vec<SeenVegetable>,
    /// The fungus patches growing on those cells, grown by the clock as herbs
    /// are (`FungusPatch::stage`): one on a felled tree only while it is
    /// cleared (`dungeon::Level::fungus_at`).
    pub fungi: Vec<SeenFungus>,
    /// The trees felled on those cells and growing back, by stage (a grown
    /// one has none: the cell's own tree stands).
    pub felled: Vec<SeenFelled>,
    /// The kinds of the wild trees (`Cell::Tree`) on those cells, standing or
    /// felled (`dungeon::Level::tree_kind_at`).
    pub trees: Vec<SeenTree>,
    /// The campfires burning on those cells (`dungeon::Level::campfire_at`).
    pub campfires: Vec<SeenCampfire>,
    /// Whether these are cells the player saw on an earlier visit (sent on
    /// arriving), rather than ones they are about to see.
    pub remembered: bool,
}

impl LevelChunk {
    /// The positions of the cells the mask includes, in bit order.
    pub fn positions(&self) -> impl Iterator<Item = (i64, i64)> + '_ {
        let (cx, cy) = self.chunk;
        (0..64i64)
            .filter(|bit| self.mask & (1 << bit) != 0)
            .map(move |bit| {
                (
                    cx * LEVEL_CHUNK_SIZE + bit % LEVEL_CHUNK_SIZE,
                    cy * LEVEL_CHUNK_SIZE + bit / LEVEL_CHUNK_SIZE,
                )
            })
    }

    /// The included cells with their positions, in bit order.
    pub fn cells(&self) -> impl Iterator<Item = (i64, i64, Cell)> + '_ {
        self.positions()
            .zip(&self.cells)
            .map(|((x, y), &cell)| (x, y, cell))
    }
}

/// A herb patch on a cell (`shared::herb`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenHerb {
    pub x: i64,
    pub y: i64,
    pub patch: crate::herb::HerbPatch,
}

/// A fruit plant on a cell (`shared::fruit`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenFruit {
    pub x: i64,
    pub y: i64,
    pub plant: crate::fruit::FruitPlant,
}

/// A vegetable plant on a cell (`shared::vegetable`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenVegetable {
    pub x: i64,
    pub y: i64,
    pub plant: crate::vegetable::VegetablePlant,
}

/// A fungus patch on a cell (`shared::fungus`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenFungus {
    pub x: i64,
    pub y: i64,
    pub patch: crate::fungus::FungusPatch,
}

/// A tree felled on a cell, and how far it has grown back
/// (`dungeon::Level::felled_at`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenFelled {
    pub x: i64,
    pub y: i64,
    pub stage: crate::tree::TreeStage,
}

/// A wild tree's kind on a cell (`dungeon::Level::tree_kind_at`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenTree {
    pub x: i64,
    pub y: i64,
    pub kind: crate::tree::TreeKind,
}

/// A campfire burning on a cell, with the pieces of kindling it has left
/// (`shared::campfire`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenCampfire {
    pub x: i64,
    pub y: i64,
    pub pieces: u8,
}

/// A staircase as the player sees it: where it leads stays with the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenStairs {
    pub x: i64,
    pub y: i64,
    pub direction: StairsDirection,
    /// The way it goes down, as a grid step from its top end to its bottom
    /// end (`MadeLevels::stairs_descend`), the same on both levels it joins.
    pub descends: (i64, i64),
    /// What it is built as (`Site::stairs_style`), the same at both ends.
    pub style: StairsStyle,
    /// Its top end is out in the open, so daylight comes down it.
    pub open_to_sky: bool,
}

#[cfg(test)]
mod tests;
