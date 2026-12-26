//! Who lives on each level: populating levels, moving mobs aside, stairs taken and saving them.

use shared::clearance::{Crowding, Other};
use shared::creature::CreatureKind;
use shared::dungeon::line_is_clear;
use shared::id::Id;
use shared::mob::{Floor, Lair, Memory, hive_spawns, site_spawns};
use shared::poi::Poi;
use shared::protocol::CharacterId;
use shared::relief::LevelGround;
use shared::sheet::Feeling;
use shared::site::SiteLevel;
use shared::spot::Spot;
use std::collections::{BTreeMap, BTreeSet};

use super::scent::Went;
use super::{Doing, Mob, Population, StairsTaken, dressed, nearest_free};
use crate::ServerWorld;
use crate::ids::new_id;
use crate::storage::{SavedMob, SiteId};

impl ServerWorld {
    /// Makes sure a level about to be used has its mobs. Each keeps the id it was
    /// first given, saved with the site.
    /// `ground` is the kind it has, for its shape (`Population::relief`);
    /// `floor` which of the site's levels, as its quest boss is on the deepest
    /// and some kinds live only deep down or in basements.
    pub(crate) fn populate(
        &mut self,
        (id, poi): (SiteId, Poi),
        floor: Floor,
        level: &SiteLevel,
        ground: &LevelGround,
    ) {
        let (index, levels) = (floor.index, floor.levels);
        if self.populations.0.contains_key(&(id, index)) {
            return;
        }
        let stairs: Vec<_> = level.stairs.iter().map(|s| (s.x, s.y)).collect();
        let relief = ground.relief(&self.ground, &level.level, &stairs);
        // A first level set into the wilderness: those about there stay there.
        let about = match id {
            SiteId::Poi(_) if index == 0 => super::wild::take_site_mobs_back(self, id),
            _ => BTreeSet::new(),
        };
        let land = self.habitat_of_poi(&poi);
        let mut plan = match id {
            SiteId::DevArea(area) => area.spawns(level),
            SiteId::Saved(key) => self.saved_areas.spawns(key, index, level),
            // The inn's folk are its own (`sites::populate_folk`, below).
            SiteId::Inn | SiteId::InnInstance(_) | SiteId::InnRoom(_) => Vec::new(),
            // A quest's own dungeon: its own creatures, enough for its count.
            SiteId::Quest { quest, .. } => match crate::quests::dungeon_of(self, quest) {
                Some(dungeon) => dungeon.spawns(index, &level.level, &stairs),
                None => Vec::new(),
            },
            // A natural cave's deepest level may be a hive's, and then only its.
            _ => match hive_spawns(
                poi.seed,
                (index, levels),
                poi.kind,
                &level.level,
                &stairs,
                &self.populations.1,
            ) {
                hive if hive.is_empty() => {
                    site_spawns(poi.seed, Lair::of(&poi, floor), level, &stairs, land)
                }
                hive => hive,
            },
        };
        if let SiteId::Poi(_) = id {
            let boss =
                super::quest_mobs::boss_spawn(self, &poi, (index, levels), (&level.level, &stairs));
            plan.extend(boss);
        }
        let self_tick = self.action_clock.ticks();
        let made_at = self.made_now();
        let dragons = self.pois.dragons();
        let saved = self.site_mut(id).levels.entry(index).or_default();
        let unsettled = std::mem::take(&mut saved.unsettled);
        let mut scents = std::mem::take(&mut saved.scents);
        scents.sweep(self_tick);
        let records = saved.records.clone();
        let dead = saved.dead.clone();
        let mut due = BTreeSet::new();
        let tick = self_tick;
        let mobs = plan
            .into_iter()
            .filter(|spawn| !dead.contains(&spawn.number) && !about.contains(&spawn.number))
            .map(|spawn| {
                let spawn = spawn.on_planet(dragons);
                let carried_on = unsettled.get(&spawn.number);
                let id = *saved.mobs.entry(spawn.number).or_insert_with(new_id);
                let carrying = saved
                    .records
                    .entry(id)
                    .or_default()
                    .gear
                    .get_or_insert_with(|| {
                        dressed(
                            spawn.kind,
                            &spawn.attributes,
                            &spawn.gear,
                            spawn.coins,
                            made_at,
                            &land,
                        )
                    })
                    .clone();
                if carried_on.is_some() {
                    due.insert((tick, id));
                }
                let mut mob = Mob {
                    doing: carried_on.map_or(Doing::Idle, |saved| saved.doing),
                    memory: records
                        .get(&id)
                        .map_or_else(Memory::default, |r| r.memory.clone()),
                    ..Mob::new(id, &spawn, &carrying, index)
                };
                if let Some(saved) = carried_on {
                    // Older saves have only the cell: its middle.
                    mob.place(saved.spot.unwrap_or(Spot::middle_of(saved.position)));
                }
                mob
            })
            .collect();
        let population = Population {
            mobs,
            level: level.level.clone(),
            stairs,
            relief,
            doors: Some(super::MobDoors {
                poi,
                open: level.level.with_doors_open(),
            }),
            due,
            away: 0,
            empty_since: None,
            scents,
            last_at: BTreeMap::new(),
            noises: Vec::new(),
            sounds: Vec::new(),
            hives: Default::default(),
        };
        self.populations.0.insert((id, index), population);
        crate::sites::inn::populate_folk(self, (id, index));
    }

    /// The mobs about a player on `place`, as far as their moves go
    /// (`clearance::crowd`): enemies block, the rest are squeezed past. Other
    /// players are walked through, so they aren't here.
    pub(crate) fn crowd_round(
        &self,
        place: (SiteId, u32),
        kind: CreatureKind,
        character: Option<&CharacterId>,
    ) -> Vec<Other> {
        let Some(population) = self.populations.0.get(&place) else {
            return Vec::new();
        };
        let crowding = |mob: &Mob| match mob.feeling_shown(kind, character) {
            Feeling::Unfriendly => Crowding::Block,
            _ => Crowding::Squeeze,
        };
        population
            .mobs
            .iter()
            .map(|mob| Other {
                at: mob.spot,
                size: mob.size(),
                crowding: crowding(mob),
            })
            .collect()
    }

    /// A player has arrived on this cell, not by a step: a mob there moves to the
    /// nearest free cell it can stand on.
    pub(crate) fn move_mob_aside(&mut self, place: (SiteId, u32), cell: (i64, i64)) {
        let Some(population) = self.populations.0.get_mut(&place) else {
            return;
        };
        let Some(index) = population.mobs.iter().position(|mob| mob.position == cell) else {
            return;
        };
        let taken = |spot: (i64, i64)| population.mobs.iter().any(|mob| mob.position == spot);
        if let Some(spot) = nearest_free(&population.level, cell, taken) {
            population.mobs[index].put(spot);
        }
    }

    /// Mobs after someone who has just taken stairs, and saw, follow if they can.
    pub(crate) fn saw_stairs_taken(&mut self, taken: StairsTaken) {
        let place = (taken.site, taken.from_level);
        let now = self.action_clock.ticks();
        let Some(population) = self.populations.0.get_mut(&place) else {
            return;
        };
        // Their trail leads up or down here (nobody in god mode is in `last_at`).
        if let Some((_, strength)) = population.last_at.remove(&taken.who) {
            let went = Went::Stairs {
                to_level: taken.to_level,
                arrives: taken.arrives,
            };
            population
                .scents
                .lay(taken.who, taken.stairs, went, strength, now);
        }
        for mob in &mut population.mobs {
            if let Doing::Going { after, gap, .. } = mob.doing
                && after == taken.who
                && !mob.peaceful()
                && mob.kind.def().uses_stairs
                && line_is_clear(&population.level, mob.position, taken.stairs)
            {
                mob.doing = Doing::Following {
                    after,
                    stairs: taken.stairs,
                    to_level: taken.to_level,
                    arrives: taken.arrives,
                    gap,
                };
            }
        }
    }

    /// Notes in the sites' saves which mobs aren't at rest, to carry on after a
    /// restart. Those on other levels start again from home.
    pub(crate) fn save_mobs(&mut self) {
        let mut notes = Vec::new();
        for (&(site, level), population) in &self.populations.0 {
            // A wild area's number isn't a level, and only changes are kept
            // there: its mobs and scent start again after a restart.
            if site == SiteId::Wilderness {
                continue;
            }
            let unsettled: BTreeMap<u32, SavedMob> = population
                .mobs
                .iter()
                .filter(|mob| {
                    mob.doing != Doing::Idle
                        && mob.home_level == level
                        && mob.way_back.is_empty()
                        && mob.is_kept()
                })
                .map(|mob| {
                    let saved = SavedMob {
                        position: mob.position,
                        spot: Some(mob.spot),
                        doing: mob.doing,
                    };
                    (mob.number, saved)
                })
                .collect();
            let scents = population.scents.clone();
            notes.push((site, level, unsettled, scents));
        }
        for (site, level, unsettled, scents) in notes {
            let known = self.site(site).levels.get(&level);
            let same =
                known.is_none_or(|saved| saved.unsettled == unsettled && saved.scents == scents);
            let nothing = unsettled.is_empty() && scents.is_empty();
            if !same || (known.is_none() && !nothing) {
                let saved = self.site_mut(site).levels.entry(level).or_default();
                saved.unsettled = unsettled;
                saved.scents = scents;
            }
        }
    }
}

impl Population {
    /// Mob `mob`'s energy has changed: its turn comes when it can now act. One
    /// at rest, with no turn to come, stays at rest.
    pub(super) fn turn_again(&mut self, mob: Id, tick: u64) {
        let Some(one) = self.mobs.iter().find(|one| one.id == mob) else {
            return;
        };
        let due = one.next_due(tick);
        if self.due.iter().any(|&(_, id)| id == mob) {
            self.due.retain(|&(_, id)| id != mob);
            self.due.insert((due, mob));
        }
    }

    /// Whether every mob is at rest on its own level, so nothing is going on
    /// here.
    pub(super) fn is_settled(&self) -> bool {
        let at_rest = |mob: &Mob| mob.doing == Doing::Idle && mob.way_back.is_empty();
        self.away == 0 && self.mobs.iter().all(at_rest)
    }
}
