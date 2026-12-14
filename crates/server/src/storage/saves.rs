//! What is saved: worlds, sites, levels, mobs, buildings, characters and visits.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use shared::ability::ActionBar;
use shared::dungeon::Cell;
use shared::id::Id;
use shared::item::{Inventory, Item};
use shared::poi::{ChunkPos, PoiKind};
use shared::protocol::CharacterId;
use shared::quest::QuestId;
use shared::sheet::Sheet;
use shared::site::DevArea;
use shared::spot::Spot;
use shared::world::WorldId;
use std::collections::{BTreeMap, BTreeSet};

use super::mob_record::{MobRecord, SavedMob};
use super::spot_map::SpotMap;

/// Which site: a world map poi's, or a made-up one (dev tools).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SiteId {
    /// The site of the poi in this world map chunk.
    Poi(ChunkPos),
    /// Developer tools: a site of this kind and map seed, a building ruined
    /// this much.
    Dev { kind: PoiKind, seed: u64, ruin: u8 },
    /// Developer tools: a Dev Area made from these choices. Never kept: it is
    /// forgotten when made again and when left.
    DevArea(DevArea),
    /// The world's wilderness (`shared::wilderness`): what players have
    /// changed of it, and what they have left there.
    Wilderness,
    /// A quest's own dungeon (`shared::quest::QuestDungeon`): this
    /// character's copy, made on first entering, forgotten when it resets.
    Quest {
        character: CharacterId,
        quest: QuestId,
    },
    /// The Way Inn (`shared::inn`) as it was kept before instances, with the
    /// world its players came into the Hall from: only read from older saves,
    /// where a visit to it puts them into an instance instead.
    Inn,
    /// One of The Way Inn's instances (`sites/inn`), of at most 30 players:
    /// kept by the home world while anyone is in it, never saved.
    InnInstance(u32),
    /// A character's own rooms in The Way Inn (`sites/inn/own_room.rs`),
    /// saved with them (`CharacterSave::inn_room`), never as a site.
    InnRoom(CharacterId),
}

impl SiteId {
    /// The Way Inn, an instance of it or (older saves) the one per world.
    pub(crate) fn is_inn(self) -> bool {
        matches!(self, Self::Inn | Self::InnInstance(_))
    }

    /// Never kept in a site's file: the inn's instances, and own rooms (kept
    /// with their character).
    pub(crate) fn never_saved(self) -> bool {
        matches!(self, Self::InnInstance(_) | Self::InnRoom(_))
    }
}

/// A site's file: made the first time anyone enters it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SiteSave {
    /// The `FORGET_BEFORE` it was saved under.
    pub forgotten_to: u32,
    /// The generator version it was first made with (`Generator::version`):
    /// it is always generated with this one.
    pub version: u32,
    /// Its levels that have been visited, by index.
    pub levels: BTreeMap<u32, LevelSave>,
}

/// A visited site level.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LevelSave {
    /// When someone was last on it (seconds since 1970): it resets after
    /// nobody has been for a while, once there are spawns to bring back.
    pub last_visit: u64,
    /// Cells changed by players (dug, broken), applied over the generated
    /// level every time; a reset never undoes them.
    pub changes: BTreeMap<(i64, i64), Cell>,
    /// A town's buildings that players have dealt with, by `RoomId`.
    pub buildings: BTreeMap<u16, BuildingSave>,
    /// The ids of the level's mobs, by which of its spawns they are. A mob keeps its
    /// id while it lives, so what it remembers stays with it.
    pub mobs: BTreeMap<u32, Id>,
    /// What mobs have come to know and own, kept while they live.
    pub records: BTreeMap<Id, MobRecord>,
    /// Mobs that weren't at rest when last saved, by number, to carry on.
    pub unsettled: BTreeMap<u32, SavedMob>,
    /// The bags on the ground by where each is, their insides oldest first.
    /// Stays until taken: a reset never touches it.
    #[serde(default)]
    pub ground: SpotMap<Vec<Item>>,
    /// Which of its spawns have died, by number: they aren't made again.
    #[serde(default)]
    pub dead: BTreeSet<u32>,
    /// Everyone's scent marks, while any nose could still smell them.
    #[serde(default)]
    pub scents: crate::entities::Scents,
    /// Doors someone has opened, closed or broken, by cell: the rest are as
    /// rolled (`shared::door::starting_door`). A reset never undoes them.
    #[serde(default)]
    pub doors: BTreeMap<(i64, i64), shared::door::Door>,
    /// Whether some of its doors have been locked and their keys given out,
    /// which happens once (`sites/doors/locks.rs`).
    #[serde(default)]
    pub locks_placed: bool,
    /// Its traps, placed once after its locks (`sites/traps.rs`); `None` until then.
    #[serde(default)]
    pub traps: Option<Vec<shared::trap::SetTrap>>,
    /// Whether its cellar casks have been put on the ground, which happens
    /// once, on the wilderness's ground for a first level (`sites/cellar.rs`).
    #[serde(default)]
    pub cellar_stocked: bool,
    /// Crafting benches' tools, by the bench's cell (`Piece::at`; a first
    /// level's in its own site's save, wherever it is played). A reset never
    /// clears them (`sites/benches`).
    #[serde(default)]
    pub benches: BTreeMap<(i64, i64), shared::crafting_bench::BenchTools>,
    /// Whether its generated benches have been given their starting tools,
    /// which happens once.
    #[serde(default)]
    pub benches_stocked: bool,
    /// Whether its generated racks have been stocked and its fireplaces lit,
    /// which happens once (`sites/furnishings.rs`).
    #[serde(default)]
    pub furnishings_stocked: bool,
    /// Cask racks' casks, by the rack's cell, as benches' tools
    /// (`sites/benches`).
    #[serde(default)]
    pub racks: BTreeMap<(i64, i64), shared::cask_rack::RackCasks>,
    /// Wine and spirit racks' bottles, by the rack's cell, as cask racks'
    /// casks.
    #[serde(default)]
    pub bottle_racks: BTreeMap<(i64, i64), shared::bottle_rack::RackBottles>,
    /// Bar counters' vessels, by the counter's cell, as racks' (tavern
    /// furniture plan PR 3).
    #[serde(default)]
    pub bars: BTreeMap<(i64, i64), shared::bar::BarVessels>,
    /// Fireplaces' log baskets and fires, by the fireplace's cell, as racks'
    /// (tavern furniture plan PR 4).
    #[serde(default)]
    pub fireplaces: BTreeMap<(i64, i64), shared::fireplace::Fireside>,
    /// Chests' and wardrobes' insides, by the piece's cell, as racks'
    /// (tavern furniture plan PR 7).
    #[serde(default)]
    pub stores: BTreeMap<(i64, i64), shared::chest::Stored>,
    /// Pieces with places (benches, cask, wine and spirit racks, bar
    /// counters, fireplaces, chests, wardrobes) made with the developer tools
    /// (Create Crafting Bench, Place Furniture), put on the level each time.
    #[serde(default)]
    pub made_benches: Vec<shared::furniture::Piece>,
    /// Furniture players put down in their own rooms at the inn (woodwork
    /// plan PR 6), with the item each came from and who put it there.
    #[serde(default)]
    pub placed: Vec<shared::furniture::PlacedPiece>,
    /// Campfires burning, by cell as plants are (`sites::campfires`).
    #[serde(default)]
    pub campfires: BTreeMap<(i64, i64), shared::campfire::Campfire>,
    /// The wilderness's only: blocks whose mobs have something saved (`dead`,
    /// `records`), by `(x, y)`, with when someone was last near (seconds
    /// since 1970): they reset after nobody has been for a while.
    #[serde(default)]
    pub wild_blocks: BTreeMap<(i64, i64), u64>,
    /// When each herb patch and fruit plant was last harvested (game minutes),
    /// by cell (never both on one): it grows back from then
    /// (`shared::herb::HerbPatch`, `shared::fruit::FruitPlant`). A reset never
    /// undoes it.
    #[serde(default, alias = "herbs_picked")]
    pub plants_picked: BTreeMap<(i64, i64), u64>,
    /// Trees chopped at or felled (woodcutting plan), by cell as plants are: damage kept a
    /// day, a felled one until grown again (`sites::trees`). A reset never undoes it.
    #[serde(default)]
    pub trees: BTreeMap<(i64, i64), super::TreeSave>,
    /// Corpses of animals killed here, until emptied or an hour old
    /// (`crate::corpses`).
    #[serde(default)]
    pub corpses: crate::corpses::Corpses,
}

/// Cells of a level by chunk: one bit per cell (see
/// `shared::protocol::level_chunk`).
pub type CellMasks = BTreeMap<(i64, i64), u64>;

/// A character's file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterSave {
    /// The world they are in.
    pub world: WorldId,
    /// What they know of each world they have been to, kept for going back.
    pub worlds: BTreeMap<WorldId, CharacterWorldSave>,
    /// What they carry, wherever they go.
    pub inventory: Inventory,
    /// What they are like, wherever they go.
    pub sheet: Sheet,
    /// The World Gates they have gone through, either way, by the Hall gate
    /// each pair is (`hall::GatePlace::number`): gates join worlds, so this is
    /// kept for them all.
    #[serde(default)]
    pub gates: BTreeSet<u32>,
    /// How long they have been played, in action ticks: only while their
    /// player was doing things (`connections::playtime`). Missing from older
    /// saves.
    #[serde(default)]
    pub playtime: u64,
    /// Their action bar. Older saves start with the new character's (Attack first).
    #[serde(default)]
    pub action_bar: ActionBar,
    /// How hard the game is for them; missing from older saves, which take
    /// their player's default on joining.
    #[serde(default)]
    pub difficulty: Option<shared::difficulty::Difficulty>,
    /// The role they are shown as to others (`connections::role`), if their
    /// account may be shown as another; missing from older saves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown_as: Option<shared::role::RoleId>,
    /// Their Trading setting and receive box (`connections::trade`); missing
    /// from older saves.
    #[serde(default, skip_serializing_if = "TradeSave::is_default")]
    pub trading: TradeSave,
    /// What is in their own rooms in The Way Inn (`SiteId::InnRoom`),
    /// upstairs' only: their chests' and wardrobes' insides and what lies on
    /// their floors, the same on every world. Missing from older saves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inn_room: Option<LevelSave>,
    /// How far they are through Garrick's quests at The Way Inn
    /// (`quests::tutorial`), the same on every world. Missing from older
    /// saves.
    #[serde(default, skip_serializing_if = "super::TutorialSave::is_default")]
    pub tutorial: super::TutorialSave,
}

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

pub use super::building_save::BuildingSave;
pub use super::dev_return::DevReturn;
pub use super::known_poi::KnownPoi;
pub use super::remembered::{KnownTraps, RememberedBags, RememberedDoors, RememberedTrap};
pub use super::trade_save::TradeSave;
pub use super::visit_save::VisitSave;
pub use super::world_save::{ServerSave, WorldSave};
