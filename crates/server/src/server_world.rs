//! `ServerWorld`: one world as the server holds it, its time, sites and what has been forgotten.

use bevy::prelude::*;
use shared::celestial::Celestial;
use shared::item::StackLimits;
use shared::movement::{WorldConditions, WorldGround};
use shared::poi::PoiMap;
use shared::protocol::WorldInfo;
use shared::surface::Surface;
use shared::world::{MINUTES_PER_HOUR, WORLD_MAP_VERSION, WorldParams, WorldSeed, WorldTime};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::clock::{ActionClock, ServerClock};
use super::entities::Populations;
use super::roads::RoadWorker;
use super::storage::{SAVE_FORMAT, SiteId, SiteSave, Storage, Unsaved};

mod find_item;
mod forgetting;
mod habitat;
mod inns;
mod lightning;
mod new_version;
mod sharing;
mod sky;
mod time;
mod weather;

pub(crate) use {forgetting::Forgotten, lightning::apart, sharing::Shared};

/// One world the server runs (`ServerWorlds` holds them all).
pub struct ServerWorld {
    pub seed: WorldSeed,
    pub pois: PoiMap,
    /// The world's width in grid points: `x` wraps at this.
    pub width: i64,
    /// The ground as far as walking goes.
    pub(crate) ground: WorldGround,
    /// Works out the roads between towns (shared by every world).
    roads: Arc<RoadWorker>,
    /// Every herb on the server, its mods' too: the same for every world.
    pub(crate) herbs: Arc<shared::herb::Herbs>,
    /// The steps along every road found so far, which cost less.
    pub(crate) road_steps: shared::road::RoadSteps,
    /// The rivers, and the points they run through near where anyone walked, which are waded.
    pub(crate) rivers: shared::river::Rivers,
    pub(crate) river_points: shared::river::RiverPoints,
    params: WorldParams,
    celestial: Celestial, // the suns and moons: tides, mist's hour
    pub(crate) server_clock: ServerClock, // what `time` is worked out from
    /// The world's time: game minutes since it began, by the server's clock.
    time: WorldTime,
    pub(crate) action_clock: ActionClock, // what creatures' energy goes by
    pub(crate) dark_gates: super::dark_gates::GateStore, // every planet's, shared by every world
    /// The time's whole hours: the tide follows this, moving once an hour.
    pub(crate) hour: u32,
    /// `time` has been moved or sped up, which everyone in the world needs telling.
    pub(crate) clock_moved: bool,
    pub(crate) lightning_second: i64, // the server clock's second last looked in
    pub(crate) lightning_asked: BTreeSet<shared::id::Id>, // by them now (developer tools)
    /// Each level's weather as last worked out, and Fog Here's (`sites::weather`).
    pub(crate) level_weather: crate::sites::LevelWeathers,
    /// The weather and climate, for lightning and levels' weather (`server_world/weather.rs`).
    weather: shared::weather::WeatherField,
    climate: shared::climate::Climate,
    pub(crate) storage: Storage,
    /// The sites entered so far (loaded when first needed).
    pub(super) sites: BTreeMap<SiteId, SiteSave>,
    unsaved_sites: Unsaved<SiteId>,
    pub(crate) save_soon: bool, // save everything this tick (`connections::save_due`)
    /// Sites whose saves couldn't be reached: blank in `sites`, never saved over the real one.
    unreachable_sites: BTreeSet<SiteId>,
    pub(crate) populations: Populations, // who is on the site levels in use
    pub(crate) litter: crate::sites::Litter, // left lying in the inn's instances, and since when
    pub(crate) inn_restocked: crate::sites::Restocked, // racks last refilled
    pub(crate) died: BTreeSet<shared::id::Id>, // since entities::sync told who's seen
    /// Creatures harmed lately, told to others who see them (`entities::sync`).
    pub(crate) harmed: Vec<crate::combat::Harm>,
    /// Abilities begun or called off lately, told to others who see who began them.
    pub(crate) acted: Vec<crate::entities::Acted>,
    /// Casts' gestures and what players were busy at lately, told to others who see them.
    pub(crate) cast_news: Vec<(shared::id::Id, shared::protocol::CastNews)>,
    pub(crate) busy: Vec<(shared::id::Id, shared::protocol::Busy, u32)>,
    pub(crate) kills: Vec<crate::entities::Kill>, // since entities::sync told who helped
    /// Doors changed lately (`sites::share_doors`), and where players stood then.
    pub(crate) door_changes: Vec<crate::sites::DoorChange>,
    pub(crate) plant_changes: Vec<crate::sites::PlantChange>, // herbs picked, for share_plants
    pub(crate) bench_changes: Vec<crate::sites::BenchKey>,
    /// Trees chopped at, felled or grown lately, for `sites::share_trees`.
    pub(crate) tree_changes: Vec<crate::sites::TreeChange>,
    pub(crate) furniture_changes: Vec<crate::sites::FurnitureChange>, // put down by hand (dev tools)
    pub(crate) standing: crate::sites::Standing,
    pub(crate) mobs_frozen: bool, // Freeze Mobs: no mob here thinks or moves
    pub(crate) stacks: StackLimits, // how big stacks of items may get here
    pub(crate) spell_marks: crate::sites::SpellMarks, // ice and steam from spells
    pub(crate) blood: crate::blood::BloodPools, // blood on levels, never saved
    /// Sites forgotten since `connections::handle_messages` looked, to put others out of.
    forgotten: Forgotten,
    /// The wilderness's generator and what was made of it lately.
    pub(crate) wilderness: crate::wilderness::WildernessMaps,
    pub(crate) quests: crate::quests::TownQuests, // each town's, as worked out so far
    pub(crate) traps: crate::sites::traps::TrapsInPlay, // traps at work, never saved
    pub(crate) saved_areas: crate::sites::saved_area::SavedAreas, // Saved Areas loaded lately, never saved
}

impl ServerWorld {
    /// A world that is never saved, with clocks of its own (tests).
    pub fn new(seed: WorldSeed) -> Self {
        Self::open(seed, Storage::none()).expect("nothing to read")
    }

    /// `open_in`, with clocks and a road thread of its own (tests).
    pub(crate) fn open(seed: WorldSeed, storage: Storage) -> Result<Self, String> {
        Self::open_in(seed, storage, &Shared::new(0.0, 0))
    }

    /// The world saved in `storage`, or a new one (saved straight away), going
    /// by `shared`'s clocks. An error if the save can't be read or was made by
    /// a newer server.
    pub(crate) fn open_in(
        seed: WorldSeed,
        storage: Storage,
        shared: &Shared,
    ) -> Result<Self, String> {
        let saved = storage.load_world()?;
        let kept = crate::quests::Remembered::from_save(saved.as_ref());
        let now = shared.clock.seconds();
        let mut changed = saved.is_none();
        let time = match saved {
            Some(save) => {
                if save.format > SAVE_FORMAT {
                    return Err(format!(
                        "it was saved in format {}; this server reads up to {SAVE_FORMAT}",
                        save.format
                    ));
                }
                if save.seed != seed {
                    return Err("its saved seed isn't the one asked for".into());
                }
                // Worlds before 5 (generators rolled per world) were wiped with
                // the saves (`OLDEST_SAVE_FORMAT`). 6 only added oases, 7 only
                // moved the World Gates (8): older worlds carry on.
                if !(5..=WORLD_MAP_VERSION).contains(&save.world_map_version) {
                    return Err(format!(
                        "it was made with world map version {}; this server has {WORLD_MAP_VERSION}",
                        save.world_map_version
                    ));
                }
                // Its time has run on since saved, as the server's clock has; from
                // now if saved before that clock was (or another server's, ahead).
                changed = save.server_clock.is_none();
                let then = save.server_clock.unwrap_or(now).min(now);
                WorldTime::at(save.clock, then, save.rate)
            }
            None => WorldTime::at(0.0, now, Default::default()),
        };
        let params = WorldParams::from_seed(seed.terrain());
        let minutes = time.minutes(now);
        let world = Self {
            pois: PoiMap::new(&params, seed.pois()),
            width: Surface::new(&params).width(),
            ground: WorldGround::new(&params),
            roads: shared.roads.clone(),
            herbs: shared.herbs.clone(),
            road_steps: shared::road::RoadSteps::new(Surface::new(&params).width()),
            rivers: shared::river::Rivers::new(&params),
            river_points: shared::river::RiverPoints::default(),
            celestial: Celestial::from_seed(params.seed),
            server_clock: shared.clock.clone(),
            time,
            action_clock: shared.action_clock.clone(),
            dark_gates: shared.dark_gates.clone(),
            hour: (minutes / MINUTES_PER_HOUR) as u32,
            clock_moved: false,
            lightning_second: now.floor() as i64,
            lightning_asked: BTreeSet::new(),
            weather: shared::weather::WeatherField::new(&params),
            climate: shared::climate::Climate::new(&params),
            seed,
            storage,
            sites: BTreeMap::new(),
            unsaved_sites: Unsaved::default(),
            unreachable_sites: BTreeSet::new(),
            populations: Populations::new(shared),
            litter: default(),
            inn_restocked: default(),
            died: BTreeSet::new(),
            harmed: Vec::new(),
            acted: Vec::new(),
            cast_news: Vec::new(),
            busy: Vec::new(),
            kills: Vec::new(),
            door_changes: Vec::new(),
            plant_changes: Vec::new(),
            bench_changes: Vec::new(),
            tree_changes: Vec::new(),
            furniture_changes: Vec::new(),
            standing: Default::default(),
            mobs_frozen: false,
            save_soon: false,
            stacks: crate::stack_limits::from_environment(),
            spell_marks: default(),
            level_weather: default(),
            blood: default(),
            forgotten: Forgotten::default(),
            wilderness: crate::wilderness::WildernessMaps::new(&params),
            quests: crate::quests::TownQuests::new(&params, kept, minutes),
            traps: default(),
            saved_areas: default(),
            params,
        };
        // Only new worlds, and those saved before going by the server's clock:
        // otherwise `world.ron` only changes when its time is moved.
        if changed {
            world.save_world();
        }
        Ok(world)
    }

    /// What decides where can be walked now.
    pub(crate) fn conditions(&self) -> WorldConditions {
        WorldConditions {
            water: self.params.water_level(&self.celestial, self.hour as f64),
            ice: true,
        }
    }

    /// Loads what is saved about a site, or makes it new (with its generator's
    /// current version) if nobody has been in. An error if its save couldn't be
    /// reached. Done on going into a site, where someone can be told, so that
    /// `site` doesn't need to fail.
    pub(crate) fn open_site(&mut self, id: SiteId) -> Result<(), String> {
        if self.sites.contains_key(&id) && !self.unreachable_sites.contains(&id) {
            return Ok(());
        }
        let version = self.new_version(id);
        // The inn's instances and own rooms are never saved as sites
        // (`sites/inn`).
        let saved = match id.never_saved() {
            true => None,
            false => self.storage.load_site(id)?,
        };
        let save = saved.unwrap_or_else(|| {
            self.unsaved_sites.mark(id);
            SiteSave {
                version,
                ..default()
            }
        });
        self.unreachable_sites.remove(&id);
        self.sites.insert(id, save);
        Ok(())
    }

    /// What is saved about a site. Normally open already; if it isn't and its save
    /// can't be reached, it is blank for now and not saved.
    pub(crate) fn site(&mut self, id: SiteId) -> &mut SiteSave {
        if !self.sites.contains_key(&id)
            && let Err(error) = self.open_site(id)
        {
            error!("Using a blank {id:?}, which won't be saved: {error}");
            self.unreachable_sites.insert(id);
            let save = SiteSave {
                version: self.new_version(id),
                ..default()
            };
            self.sites.insert(id, save);
        }
        self.sites.get_mut(&id).expect("just made sure")
    }

    /// `site`, to be saved: something about it is changing.
    pub(crate) fn site_mut(&mut self, id: SiteId) -> &mut SiteSave {
        self.unsaved_sites.mark(id);
        self.site(id)
    }

    /// Saves the sites that have changed.
    pub(crate) fn save_sites(&mut self) {
        for id in self.unsaved_sites.take() {
            if let Some(save) = self.sites.get(&id)
                && !self.unreachable_sites.contains(&id)
                && !id.never_saved()
            {
                self.storage.save_site(id, save);
            }
        }
    }

    /// What a joining client is told about the world.
    pub fn info(&self) -> WorldInfo {
        WorldInfo {
            id: self.seed.id(),
            terrain_seed: self.seed.terrain(),
            world_map_version: WORLD_MAP_VERSION,
            gates: self.gates(),
        }
    }
}
