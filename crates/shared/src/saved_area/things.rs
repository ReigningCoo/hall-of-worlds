//! The server's things on a level, as its saves keep them (`LevelSave`):
//! shared types, so the server copies them in and out.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::bar::BarVessels;
use crate::bottle_rack::RackBottles;
use crate::campfire::Campfire;
use crate::cask_rack::RackCasks;
use crate::chest::Stored;
use crate::crafting_bench::BenchTools;
use crate::door::Door;
use crate::fireplace::Fireside;
use crate::furniture::Piece;
use crate::item::Item;
use crate::spot::Spot;
use crate::trap::SetTrap;
use crate::woodcutting::Damage;

/// A tree chopped at or felled: damage kept a day, a felled one until it is
/// grown again (the server's `TreeSave`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TreeState {
    pub damage: Option<Damage>,
    /// The game minute it was felled.
    pub felled: Option<u64>,
}

/// What lies on and in a level, by place. A loaded area starts with exactly
/// this: nothing is rolled on top (no locks, traps or stock of its own).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedThings {
    /// Bags on the ground by where each is, their insides oldest first.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub ground: BTreeMap<Spot, Vec<Item>>,
    /// Doors as they are (open, closed, broken), by cell.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub doors: BTreeMap<(i64, i64), Door>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub traps: Vec<SetTrap>,
    /// Crafting benches' tools, by the bench's cell.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub benches: BTreeMap<(i64, i64), BenchTools>,
    /// Cask racks' casks, by the rack's cell.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub racks: BTreeMap<(i64, i64), RackCasks>,
    /// Wine and spirit racks' bottles, by the rack's cell.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub bottle_racks: BTreeMap<(i64, i64), RackBottles>,
    /// Bar counters' vessels, by the counter's cell.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub bars: BTreeMap<(i64, i64), BarVessels>,
    /// Fireplaces' log baskets and fires, by the fireplace's cell.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fireplaces: BTreeMap<(i64, i64), Fireside>,
    /// Chests' and wardrobes' insides, by the piece's cell.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub stores: BTreeMap<(i64, i64), Stored>,
    /// Pieces with places made with the developer tools, put on the level.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub made_benches: Vec<Piece>,
    /// Campfires burning, by cell.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub campfires: BTreeMap<(i64, i64), Campfire>,
    /// When each herb patch or fruit plant was last picked (game minutes).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub plants_picked: BTreeMap<(i64, i64), u64>,
    /// Trees chopped at or felled, by cell.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub trees: BTreeMap<(i64, i64), TreeState>,
}

impl SavedThings {
    /// Whether nothing is kept.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}
