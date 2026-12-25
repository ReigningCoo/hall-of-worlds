//! Furniture with places' messages (crafting benches plan PR 2, generalised
//! by the tavern furniture plan PR 1): putting things on a crafting bench or
//! cask rack and taking them off, what the server tells of what lies on each,
//! and the developer tool that makes a bench.

use serde::{Deserialize, Serialize};

use crate::furniture::{Held, Piece};
use crate::id::Id;
use crate::item::{ItemKind, Quality};

/// About a piece with places (`furniture::Holder`: a crafting bench, a cask
/// rack) at `bench`, any cell of it on the player's level: with `on_top` the
/// one standing on furniture there (a spirit rack on a bar counter), else
/// the one on the floor. It must be within the player's reach (`ClientMessage::Bench`). Answered with
/// `Inventory`, and `BenchNews::Tools` for everyone who has the piece, or
/// `BenchNews::Refused`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BenchAsk {
    /// Put this carried item on it; a bench's tool of the same kind there
    /// comes back to the player (a swap).
    Put {
        bench: (i64, i64),
        on_top: bool,
        item: Id,
    },
    /// Take this tool (or cask) off it, into what is carried (or onto the ground if it
    /// won't fit).
    Take {
        bench: (i64, i64),
        on_top: bool,
        item: Id,
    },
    /// At the bar counter at `bench`, pour `from`, a cask, vessel or bottle
    /// lying on drink storage in the bar's room (`bar::room_storage`), into
    /// `into`, a carried vessel, by the pour rule (`shared::pour`, a tap
    /// carried to draw from a cask). Answered with `Inventory` and
    /// `BenchNews::Tools` for the piece poured from; refused, only logged.
    Pour {
        bench: (i64, i64),
        from: Id,
        into: Id,
    },
    /// Developer tools: make a crafting bench (`DevBench`).
    Dev(DevBench),
    /// Furniture in the player's own room at the inn (`FurnitureAsk`).
    Own(super::FurnitureAsk),
    /// What soaks in a Tannery's Vat, or taking out what is ready
    /// (`leatherwork::VatAsk`, leatherwork plan PR 5): `BenchNews::Vat`.
    Vat(crate::leatherwork::VatAsk),
}

/// About crafting benches (`ServerMessage::Bench`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BenchNews {
    /// What lies on pieces with places on the player's level as it is now: a
    /// piece's once its cells have been sent on a visit, and again whenever
    /// it changes. Each replaces what the client had for that piece.
    Tools(Vec<SeenBench>),
    /// A piece wouldn't take what was put on it (`BenchAsk::Put`). Never why,
    /// so trying things doesn't tell which kinds a craft takes (owner's).
    Refused,
    /// The hides the player sees in the Vat of the Tannery at `bench` (or
    /// the town's, `None`), with the world's game minute now (each is ready
    /// at `Soaking::ready`): after `BenchAsk::Vat` and every tanning.
    Vat {
        bench: Option<(i64, i64)>,
        hides: Vec<crate::tanning::Soaking>,
        now: u64,
    },
}

/// What lies on a piece with places as it is now (`BenchNews::Tools`): the
/// piece at `at` (`Piece::at`) on the player's level, standing on furniture
/// there or on the floor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenBench {
    pub at: (i64, i64),
    /// Whether it stands on furniture (`Furniture::stands_on_furniture`): one
    /// on the floor may have the same `at`.
    pub on_top: bool,
    pub held: Held,
    /// Whether a hearth gives heat now (`BenchTools::is_lit` by the server's
    /// clock); `false` for other benches.
    pub lit: bool,
}

/// Developer tools (Create Crafting Bench): a bench for the server to put on
/// the player's site level and keep, with these tools made new
/// (`BenchAsk::Dev`). `piece` must be a `CraftingBench` furnishing
/// could make, every cell on free floor (no wall, stairs or other furniture).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevBench {
    pub piece: Piece,
    /// Each tool and its quality; a kind left out is none.
    pub tools: Vec<(ItemKind, Quality)>,
}
