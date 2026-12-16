//! What a character knows of one world, and where they are in it: kept for
//! each world they have been to (`CharacterSave::worlds`).

use serde::{Deserialize, Serialize};
use shared::poi::ChunkPos;
use shared::spot::Spot;
use std::collections::BTreeMap;

use super::remembered::{KnownTraps, RememberedBags};
use super::saves::CellMasks;
use super::{DevReturn, KnownPoi, RememberedDoors, SiteId, VisitSave};

/// What a character knows of one world, and where they are in it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CharacterWorldSave {
    /// The `FORGET_BEFORE` it was saved under.
    pub forgotten_to: u32,
    /// Where they are on the world map (at the poi, while in a site).
    pub world_position: (i64, i64),
    /// The site level they are on, if any.
    pub visit: Option<VisitSave>,
    /// Where they are in the Hall of Worlds, in units, if they are there,
    /// having come from this world (older saves' cells read as middles).
    #[serde(default, deserialize_with = "super::spot_compat::optional_spot")]
    pub hall: Option<Spot>,
    /// While in The Way Inn: the Hall's walkway tile (in units) they stepped
    /// off into it from, where leaving it takes them back to. Kept here, as
    /// `hall` is, with the world they came into the Hall from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inn_return: Option<Spot>,
    /// The world map chunks whose poi they have seen, and what they
    /// know of it.
    pub pois: BTreeMap<ChunkPos, KnownPoi>,
    /// The cells they have seen of each site level.
    pub memory: BTreeMap<SiteId, BTreeMap<u32, CellMasks>>,
    /// The bags they last saw on each site level, as they looked then.
    #[serde(default)]
    pub bags: BTreeMap<SiteId, BTreeMap<u32, RememberedBags>>,
    /// The doors they last saw on each site level, by cell, as they were then:
    /// a secret door is here once found.
    #[serde(default)]
    pub doors: BTreeMap<SiteId, BTreeMap<u32, RememberedDoors>>,
    /// The traps they know on each site level, found or identified (traps).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub traps: BTreeMap<SiteId, BTreeMap<u32, KnownTraps>>,
    /// The traps they have set on this planet (traps plan PR 6).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own_traps: Vec<super::OwnTrap>,
    /// The generator version of each site as they last knew it: when a site's
    /// has changed, so has its map, and what they remember of it means nothing.
    pub site_versions: BTreeMap<SiteId, u32>,
    /// The level and cell they last walked out of each site from: going in
    /// again puts them back there.
    #[serde(default)]
    pub left_at: BTreeMap<SiteId, (u32, (i64, i64))>,
    /// Developer tools: where leaving a Dev Area takes them, while in one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dev_return: Option<DevReturn>,
    /// Their quests on this planet, and their standing in its towns.
    #[serde(default)]
    pub quests: super::QuestBook,
    /// Their personal map marks on this planet (`shared::map_mark`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<shared::map_mark::MapMark>,
}
