//! One level of a Saved Area: its map as text and what lies on it.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{AreaMob, SavedThings};
use crate::decor::Decor;
use crate::door::Swing;
use crate::dungeon::Cell;
use crate::fruit::FruitPlant;
use crate::fungus::FungusPatch;
use crate::furniture::Piece;
use crate::herb::HerbPatch;
use crate::site::{FieldLook, Stairs, TownBuilding, WallLook};
use crate::tree::{TreeKind, TreeStage};
use crate::vegetable::VegetablePlant;

/// One level: everything a generated `SiteLevel` holds (cells, rooms,
/// stairs, furniture, plants and the rest), the ground's heights when not
/// flat, and the server's things and mobs on it. Coordinates are the level's
/// own, as in `bounds`. Only `bounds` and `cells` must be written.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedLevel {
    /// The cells covered: `(min_x, min_y, width, height)`.
    pub bounds: (i64, i64, i64, i64),
    /// Letters this file adds to the standard ones (`cell_mark`), or changes.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub legend: BTreeMap<char, Cell>,
    /// The cells, a row of letters from the north, `width` letters each.
    pub cells: Vec<String>,
    /// Each room's cells as runs east: `(x, y, length)`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub rooms: BTreeMap<u16, Vec<(i64, i64, i64)>>,
    /// The ground's corner heights (`relief::Relief`, 240 units a cell), a
    /// row of `width + 1` numbers from the north, `height + 1` rows; none
    /// for flat ground.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heights: Option<Vec<String>>,
    /// Whether its walls are natural, wider at the foot (a cave's).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub natural_walls: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stairs: Vec<Stairs>,
    /// Where one arrives from outside, on level 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entrance: Option<(i64, i64)>,
    /// A town's buildings.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub buildings: Vec<TownBuilding>,
    /// A farm's fields and pens.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<FieldLook>,
    /// Walls round the level's buildings (forts, castles, towns).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub walls: Vec<WallLook>,
    /// How doors hang, by cell, where set.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub swings: BTreeMap<(i64, i64), Swing>,
    /// Doors that are locked.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub locked: BTreeSet<(i64, i64)>,
    /// Furniture on the floor, then any standing on it (a spirit rack on a
    /// table): one list, put down in order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub furniture: Vec<Piece>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub decor: Vec<Decor>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub herbs: BTreeMap<(i64, i64), HerbPatch>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fruit: BTreeMap<(i64, i64), FruitPlant>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub vegetables: BTreeMap<(i64, i64), VegetablePlant>,
    /// Every fungus patch kept, growing or not.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fungi: BTreeMap<(i64, i64), FungusPatch>,
    /// Wild trees' kinds, by cell.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub tree_kinds: BTreeMap<(i64, i64), TreeKind>,
    /// Trees felled and growing back, by cell.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub felled: BTreeMap<(i64, i64), TreeStage>,
    /// What the server keeps for the level: bags on the ground, chests',
    /// racks' and benches' contents, doors, traps, campfires.
    #[serde(skip_serializing_if = "SavedThings::is_empty")]
    pub things: SavedThings,
    /// Who is there.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mobs: Vec<AreaMob>,
}
