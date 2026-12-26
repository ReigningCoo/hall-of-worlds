//! Who a site's level is made with, before anything saved of it: its own
//! creatures, a hive or a dragon the level is given over to, or a quest's.

use shared::mob::{Floor, Habitat, Lair, Spawn, dragon_spawn, hive_spawns, site_spawns};
use shared::poi::Poi;
use shared::site::SiteLevel;

use crate::ServerWorld;
use crate::storage::SiteId;

/// The spawns of a level (`floor`) of a site, with its stairs' cells.
pub(super) fn plan_level(
    world: &mut ServerWorld,
    (id, poi): (SiteId, &Poi),
    floor: Floor,
    (level, stairs): (&SiteLevel, &[(i64, i64)]),
    land: Habitat,
) -> Vec<Spawn> {
    let (index, levels) = (floor.index, floor.levels);
    let boss = match id {
        SiteId::Poi(_) => super::boss_spawn(world, poi, (index, levels), (&level.level, stairs)),
        _ => None,
    };
    let mut plan = match id {
        SiteId::DevArea(area) => area.spawns(level),
        SiteId::Saved(key) => world.saved_areas.spawns(key, index, level),
        // The inn's folk are its own (`sites::populate_folk`).
        SiteId::Inn | SiteId::InnInstance(_) | SiteId::InnLower(_) | SiteId::InnRoom(_) => {
            Vec::new()
        }
        // A quest's own dungeon: its own creatures, enough for its count.
        SiteId::Quest { quest, .. } => match crate::quests::dungeon_of(world, quest) {
            Some(dungeon) => dungeon.spawns(index, &level.level, stairs),
            None => Vec::new(),
        },
        // A natural cave's deepest level may be a hive's, and then only its,
        // or a dragon's, unless a quest's boss has it.
        _ => {
            let lair = Lair::of(poi, floor);
            let hive = hive_spawns(
                poi.seed,
                (index, levels),
                poi.kind,
                &level.level,
                stairs,
                &world.populations.1,
            );
            let dragon = (hive.is_empty() && boss.is_none())
                .then(|| dragon_spawn(poi.seed, lair, &level.level, stairs))
                .flatten();
            match (hive, dragon) {
                (_, Some(dragon)) => vec![dragon],
                (hive, None) if !hive.is_empty() => hive,
                _ => site_spawns(poi.seed, lair, level, stairs, land),
            }
        }
    };
    plan.extend(boss);
    let dragons = world.pois.dragons();
    (plan.into_iter())
        .map(|spawn| spawn.on_planet(dragons))
        .collect()
}
