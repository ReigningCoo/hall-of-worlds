//! Woodwork's blanks (woodwork plan PR 2): the cuts wood stock comes in, each
//! a plank piece (`stock::Stock::Plank`) with a `WoodCut` saying which and
//! whether it is still green. A sawn Board (shop planks are Boards, seasoned),
//! riven Staves and Billets split along the grain with a Froe, and Shafts
//! shaved from them with a Drawknife.

use serde::{Deserialize, Serialize};

/// One cut of wood.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum Blank {
    /// Sawn flat: boxes, stocks, boomerangs. Every shop plank.
    #[default]
    Board,
    /// Riven long and thin: bows, prods, cask staves.
    Stave,
    /// Riven short and thick: turning, carving, clogs.
    Billet,
    /// Shaved round: arrows, bolts and darts.
    Shaft,
    // New cuts go at the end: messages carry one by its place.
}

impl Blank {
    pub const ALL: [Blank; 4] = [Self::Board, Self::Stave, Self::Billet, Self::Shaft];

    /// What a piece is called after its wood: "Oak Plank" for a Board, as
    /// shop planks always were, "Yew Stave", "Ash Billet", "Ash Shaft".
    pub fn word(self) -> &'static str {
        match self {
            Self::Board => "Plank",
            Self::Stave => "Stave",
            Self::Billet => "Billet",
            Self::Shaft => "Shaft",
        }
    }

    /// Split along the grain rather than sawn across it: better for bows,
    /// hafts, shafts and casks (owner).
    pub fn riven(self) -> bool {
        self != Self::Board
    }

    /// How thick it is, in millimetres, which sets how long it takes to
    /// season (Claude's first guesses).
    pub fn thickness_mm(self) -> u32 {
        match self {
            Self::Board => 25,
            Self::Stave => 40,
            Self::Billet => 80,
            Self::Shaft => 10,
        }
    }

    /// What one piece usually weighs when cut, in grams.
    pub fn usual_grams(self) -> u32 {
        match self {
            Self::Board => 3000,
            Self::Stave => 2000,
            Self::Billet => 1500,
            Self::Shaft => 500,
        }
    }
}

/// What woodwork knows of a piece of wood stock: its cut, and the game day it
/// was cut from green wood (none when seasoned, as shop planks are).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WoodCut {
    pub blank: Blank,
    /// The game day (`seasoning::game_day`) it was cut from a green log;
    /// pieces cut the same day join.
    pub green_day: Option<u64>,
}
