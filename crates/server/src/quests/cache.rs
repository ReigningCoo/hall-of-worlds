//! Each town's quests, worked out once and kept (`shared::quest` takes
//! milliseconds a town): its normal quests, and its dailies by day. Not
//! saved: the same seed always makes the same quests. Only what happened to
//! them is (`Remembered`: camps cleared, hirelings hired).

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use shared::companion::board::world_day;
use shared::poi::{ChunkPos, Poi};
use shared::quest::{Quest, QuestId, QuestWorld, Slot, daily_quest, town_quests};
use shared::road::Roads;
use shared::site::BuildingLook;
use shared::world::WorldParams;

use crate::ServerWorld;
use crate::sites::town_buildings;
use crate::storage::WorldSave;

/// Towns kept before all are let go.
pub(super) const MOST_TOWNS: usize = 256;

/// One world's towns' quests (`ServerWorld::quests`).
pub(crate) struct TownQuests {
    /// Which towns are joined by road (only the links are read, which are
    /// quick: no road is laid).
    roads: Roads,
    towns: HashMap<ChunkPos, Town>,
    dailies: HashMap<(ChunkPos, u16, i64), Option<Arc<Quest>>>,
    /// Each poi's boss quest, once looked for (`bosses::boss_quest`).
    pub(super) bosses: super::bosses::Bosses,
    /// Who is inside each quest dungeon copy (`dungeon_share`).
    pub(super) copies: super::Copies,
    /// Bandit camps cleared by their bounty (`camps`), saved with the world.
    pub(crate) cleared_camps: BTreeSet<ChunkPos>,
    /// Hirelings hired from boards (`hirelings`): town, building, world day
    /// and slot, gone from that board for everyone. Saved with the world, the
    /// day as its expiry: days gone by are forgotten.
    pub(crate) hired: BTreeSet<(ChunkPos, u16, u64, u8)>,
}

/// What the world's saves remember of its towns' quests (`world.ron`).
#[derive(Default)]
pub(crate) struct Remembered {
    pub(crate) cleared_camps: BTreeSet<ChunkPos>,
    pub(crate) hired: BTreeSet<(ChunkPos, u16, u64, u8)>,
}

impl Remembered {
    /// What `saved` remembers; nothing for a new world.
    pub(crate) fn from_save(saved: Option<&WorldSave>) -> Self {
        saved.map_or_else(Self::default, |save| Self {
            cleared_camps: save.cleared_camps.clone(),
            hired: save.hired.clone(),
        })
    }
}

/// A town's givers' buildings and its normal quests.
#[derive(Clone)]
pub(crate) struct Town {
    pub(crate) poi: Poi,
    pub(crate) buildings: Arc<Vec<BuildingLook>>,
    pub(crate) quests: Arc<Vec<Quest>>,
}

impl TownQuests {
    /// Towns' quests with what was `kept`; hirings from boards before the
    /// world's day at `minutes` are dropped, as those boards are gone.
    pub(crate) fn new(params: &WorldParams, kept: Remembered, minutes: f64) -> Self {
        let today = world_day(minutes.max(0.0) as u64);
        let mut hired = kept.hired;
        hired.retain(|&(_, _, day, _)| day >= today);
        Self {
            roads: Roads::new(params),
            towns: HashMap::new(),
            dailies: HashMap::new(),
            bosses: HashMap::new(),
            copies: super::Copies::default(),
            cleared_camps: kept.cleared_camps,
            hired,
        }
    }

    /// A town's quests, if they have been worked out already.
    pub(super) fn kept(&self, chunk: ChunkPos) -> Option<&Town> {
        self.towns.get(&chunk)
    }

    /// Lets every town and daily go, for tests.
    #[cfg(test)]
    pub(super) fn forget_towns(&mut self) {
        self.towns.clear();
        self.dailies.clear();
    }

    /// Whether a giver's daily of a day has been worked out, for tests.
    #[cfg(test)]
    pub(super) fn keeps_daily(&self, town: ChunkPos, building: u16, day: i64) -> bool {
        self.dailies.contains_key(&(town, building, day))
    }
}

/// The town in `chunk`, with its quests, or `None` if there is no town there.
pub(crate) fn town(world: &mut ServerWorld, chunk: ChunkPos) -> Option<Town> {
    if let Some(town) = world.quests.towns.get(&chunk) {
        return Some(town.clone());
    }
    let poi = world
        .pois
        .in_chunk(chunk)
        .filter(|poi| poi.kind.is_town())?;
    // Kept by the town's own chunk, however many times round the planet the
    // one asked for is.
    let chunk = poi.chunk;
    if let Some(town) = world.quests.towns.get(&chunk) {
        return Some(town.clone());
    }
    let buildings = town_buildings(world, &poi);
    let made = Town {
        poi,
        quests: Arc::new(with_quest_world(world, |view| {
            town_quests(view, &poi, &buildings)
        })),
        buildings: Arc::new(buildings),
    };
    let quests = &mut world.quests;
    if quests.towns.len() >= MOST_TOWNS {
        quests.towns.clear();
    }
    quests.towns.insert(chunk, made.clone());
    Some(made)
}

/// The daily quest a town's giver offers on a UTC day, if they give dailies.
pub(crate) fn daily(
    world: &mut ServerWorld,
    chunk: ChunkPos,
    building: u16,
    day: i64,
) -> Option<Arc<Quest>> {
    let town = town(world, chunk)?;
    let key = (town.poi.chunk, building, day);
    if let Some(found) = world.quests.dailies.get(&key) {
        return found.clone();
    }
    let made = with_quest_world(world, |view| {
        daily_quest(view, &town.poi, &town.buildings, building, day).map(Arc::new)
    });
    let quests = &mut world.quests;
    if quests.dailies.len() >= MOST_TOWNS {
        quests.dailies.clear();
    }
    quests.dailies.insert(key, made.clone());
    made
}

/// What the generator reads of `world` (`QuestWorld`), handed to `then`:
/// places' names, the moons, the server's herbs and the land at each poi.
pub(super) fn with_quest_world<R>(world: &ServerWorld, then: impl FnOnce(&QuestWorld) -> R) -> R {
    let ground = &world.ground;
    let name_of =
        |poi: &Poi| shared::place_name::place_name(poi.kind, poi.seed, ground.metres(poi.x, poi.y));
    let habitat_of = |poi: &Poi| world.habitat_of_poi(poi);
    then(&QuestWorld {
        pois: &world.pois,
        roads: &world.quests.roads,
        name_of: &name_of,
        moons: world.moon_count(),
        herbs: &world.herbs,
        habitat_of: &habitat_of,
    })
}

/// A quest by its id, made again from its town's seed.
pub(crate) fn quest(world: &mut ServerWorld, id: QuestId) -> Option<Quest> {
    if let Slot::Daily { building, day } = id.slot {
        return daily(world, id.town, building, day).map(|quest| (*quest).clone());
    }
    let town = town(world, id.town)?;
    town.quests.iter().find(|quest| quest.id == id).cloned()
}
