//! Quests' mobs on site levels (owner): a poi's lone quest boss, on its
//! deepest level from the start, seen by everyone, coming back (Claude) for
//! anyone on its step or who hasn't killed it; and the extras a "Slay" step
//! brings, so a quester finds enough of the kind for what they still need.

use shared::creature::CreatureKind;
use shared::dungeon::Level;
use shared::mob::{BossRank, Memory, Spawn, chosen_spawns};
use shared::poi::Poi;
use shared::quest::{boss_of, boss_tier};
use shared::rng::Seed;
use shared::sheet::Attribute;

use super::made::{BOSS_NUMBER, EXTRA_NUMBERS};
use super::{Mob, dressed};
use crate::ServerWorld;
use crate::ids::new_id;
use crate::sites::QuestGround;
use crate::storage::SiteId;

/// The most extras one arrival brings, however many are still needed.
const MOST_EXTRAS: u32 = 8;

/// How many places are looked for for each extra, to choose ones out of sight.
const PLACES_EACH: u32 = 3;

/// The quest boss of `poi`'s site, if level `index` (of `levels`) is its
/// deepest and a town's quest asks for it: rolled as a level's own, with the
/// boss's own kind and gender, from the poi's seed.
pub(crate) fn boss_spawn(
    world: &mut ServerWorld,
    poi: &Poi,
    (index, levels): (u32, u32),
    (level, stairs): (&Level, &[(i64, i64)]),
) -> Option<Spawn> {
    if index + 1 != levels || crate::quests::boss_quest(world, poi.chunk).is_none() {
        return None;
    }
    let boss = boss_of(poi);
    let seed = poi.seed.derive("quest boss").derive("spawn");
    // Clear of the stairs if there is room; on a small level (a pyramid's
    // top), anywhere it can stand.
    let mut spawn = (chosen_spawns(seed, boss.kind, 1, level, stairs).pop())
        .or_else(|| chosen_spawns(seed, boss.kind, 1, level, &[]).pop())?;
    spawn.number = BOSS_NUMBER;
    // Its gender is the story's, with that gender's bonus in place of the one
    // rolled.
    let (rolled, own) = (spawn.gender.bonus(), boss.gender.bonus());
    spawn.gender = boss.gender;
    for which in Attribute::ALL {
        let now = spawn
            .attributes
            .get(which)
            .saturating_sub(rolled.get(which));
        spawn.attributes.set(which, now + own.get(which));
    }
    spawn.make_boss(BossRank::Silver, boss_tier(poi));
    spawn.appearance = spawn.appearance.fitted(spawn.kind, boss.gender);
    Some(spawn)
}

impl ServerWorld {
    /// Where the stairs are on a level in use, which what a quest places
    /// keeps away from.
    pub(crate) fn stairs_of(&self, place: (SiteId, u32)) -> Vec<(i64, i64)> {
        (self.populations.0.get(&place)).map_or_else(Vec::new, |p| p.stairs.clone())
    }

    /// Brings a site's quest boss back on the level `ground`, if it is down
    /// there (Claude, owner: for someone on its step or who hasn't killed it).
    /// Not kept: when the level's mobs are next made it is down again, unless
    /// someone brings it back. Whether it came.
    pub(crate) fn bring_back_boss(&mut self, ground: &QuestGround) -> bool {
        let (site, index) = ground.home;
        // In the wilderness it may be about in another area.
        let about = self.populations.0.iter().any(|(place, population)| {
            let mut mobs = population.mobs.iter();
            mobs.any(|mob| mob.is_quest_boss() && mob.kept_with(place.0) == site)
        });
        let down = (self.site(site).levels.get(&index))
            .is_some_and(|saved| saved.dead.contains(&BOSS_NUMBER));
        if about || !down || !self.populations.0.contains_key(&ground.place) {
            return false;
        }
        let poi = &ground.poi;
        let on = (&ground.level, &ground.stairs[..]);
        let Some(mut spawn) = boss_spawn(self, poi, (index, ground.levels), on) else {
            return false;
        };
        spawn.position = ground.here(spawn.position);
        // Its id is a new one, and what it carries rolled again with it.
        let id = new_id();
        let made_at = self.made_now();
        let carrying = dressed(
            spawn.kind,
            &spawn.attributes,
            &spawn.gear,
            spawn.coins,
            made_at,
            &self.habitat_of_poi(poi),
        );
        let saved = self.site_mut(site).levels.entry(index).or_default();
        // What was kept of it when last brought back goes, but for what it was
        // given since.
        let last = saved.mobs.insert(BOSS_NUMBER, id);
        let last = last.and_then(|last| saved.records.remove(&last));
        let record = saved.records.entry(id).or_default();
        record.gear = Some(carrying.clone());
        record.carried = last.map(|last| last.carried).unwrap_or_default();
        let mob = Mob {
            memory: Memory::default(),
            kept_in: ground.kept_in(),
            ..Mob::new(id, &spawn, &carrying, index)
        };
        if ground.kept_in().is_some() {
            self.wilderness.came_alive(mob.home);
        }
        if let Some(population) = self.populations.0.get_mut(&ground.place) {
            population.mobs.push(mob);
        }
        true
    }

    /// Brings extras of `kind` onto the level `ground` until the site's levels
    /// in use have `wanted` of them alive (owner: for a quester's "Slay"
    /// step), where the quester doesn't see them (`seen`, a cell of theirs)
    /// if there is room. They carry nothing and are never kept. How many came.
    pub(crate) fn top_up(
        &mut self,
        ground: &QuestGround,
        (kind, wanted): (CreatureKind, u32),
        mut seen: impl FnMut((i64, i64)) -> bool,
    ) -> u32 {
        let site = ground.home.0;
        let alive: usize = (self.populations.0.iter())
            .map(|(place, population)| {
                // Not someone's companion or escort: nobody is to slay those.
                let theirs = |m: &&Mob| {
                    m.kind == kind
                        && m.kept_with(place.0) == site
                        && m.companion().is_none()
                        && m.escort.is_none()
                };
                population.mobs.iter().filter(theirs).count()
            })
            .sum();
        let short = wanted.saturating_sub(alive as u32).min(MOST_EXTRAS);
        if short == 0 {
            return 0;
        }
        let tick = self.action_clock.ticks();
        let made_at = self.made_now();
        let land = self.habitat_of_poi(&ground.poi);
        let Some(population) = self.populations.0.get_mut(&ground.place) else {
            return 0;
        };
        let seed = Seed::new(ground.poi.seed.derive("quest extras").at(&[tick as i64]));
        let places = (short * PLACES_EACH) as u8;
        let mut spawns = chosen_spawns(seed, kind, places, &ground.level, &ground.stairs);
        for spawn in &mut spawns {
            spawn.position = ground.here(spawn.position);
        }
        spawns.retain(|spawn| {
            let (x, y) = spawn.position;
            shared::movement::mob_can_stand(&population.level, x, y)
                && !population.mobs.iter().any(|mob| mob.position == (x, y))
        });
        spawns.sort_by_cached_key(|spawn| seen(spawn.position));
        spawns.truncate(short as usize);
        let first = (population.mobs.iter())
            .filter(|mob| mob.is_extra())
            .map(|mob| mob.number)
            .max()
            .map_or(EXTRA_NUMBERS, |n| n + 1);
        for (number, mut spawn) in (first..).zip(spawns.iter().cloned()) {
            spawn.number = number;
            spawn.gear.clear();
            spawn.coins = 0;
            let carrying = dressed(
                spawn.kind,
                &spawn.attributes,
                &spawn.gear,
                0,
                made_at,
                &land,
            );
            population.mobs.push(Mob {
                kept_in: ground.kept_in(),
                ..Mob::new(new_id(), &spawn, &carrying, ground.home.1)
            });
        }
        spawns.len() as u32
    }
}
