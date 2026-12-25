//! What outcomes do to the cells they land on (magic plan PR 11): Fire
//! lights fireplaces, Water and steam put fires out, ice freezes water round
//! them, steam leaves clouds blocking sight and Fog thinner, longer ones
//! (`spell::Acts`, `spell::Cloud`; fog plan PR 4); a Light
//! that reached nobody lights its spots for a while (PR 13), only for the
//! eye: everyone there is told (`SpellNews::Light`) and nothing is kept. The cells are
//! those the last where hit, creature or not, or the caster's own.

use std::collections::BTreeSet;

use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::{ServerMessage, SpellNews};
use shared::spell::{
    Acts, Cloud, ICE_SECONDS, LIGHT_SECONDS, LIT, cloud_cells, frozen_cells, utility_bonuses,
};

use super::super::Client;
use super::caster::Caster;
use super::effects::Landing;
use super::flight::tell_level;
use crate::ServerWorld;
use crate::sites::{douse, find_secret_doors, light_by_spell};

/// `count` of an outcome that `acts` so on `cells`. Whether it changed
/// anything there.
pub(super) fn act_on_cells(
    clients: &mut [Client],
    caster: &Caster,
    world: &mut ServerWorld,
    at: &Landing,
    cells: &[(i64, i64)],
    (acts, count): (Acts, u32),
) -> bool {
    let found = (caster.player())
        .is_some_and(|i| acts.identifies && find_secret_doors(&mut clients[i], cells, count));
    // A mob's spell acts on the place as a player there sees it.
    let seer = (caster.player()).or_else(|| at.present.players.iter().flatten().next().copied());
    let Some(visit) = seer.and_then(|seer| clients[seer].visit.as_ref()) else {
        return found;
    };
    let ticks = |seconds: u64| seconds * u64::from(count) * ACTION_TICKS_PER_SECOND as u64;
    let mut changed = found;
    let mut clouds = BTreeSet::new();
    for &cell in cells {
        if acts.lights {
            changed |= light_by_spell(world, visit, cell);
            changed |= crate::sites::traps::heat(world, visit, cell);
        }
        if acts.douses {
            changed |= douse(world, visit, cell);
        }
        if acts.freezes {
            let until = at.tick + ticks(ICE_SECONDS);
            for (x, y) in frozen_cells(visit.cells(), cell, count) {
                let was = visit.cells().cell(x, y);
                let key = visit.plant_key(x, y);
                changed |= world.spell_marks.freeze(key, was, until);
            }
        }
        if let Some(cloud) = acts.clouds {
            let until = at.tick + ticks(cloud.seconds());
            for (x, y) in cloud_cells(visit.cells(), cell, count) {
                world
                    .spell_marks
                    .fog(visit.plant_key(x, y), cloud.density(count), until);
                clouds.insert((x, y));
                // A cloud laid did something: harmless Fog practises by it.
                changed = true;
            }
        }
    }
    if acts.glows && !cells.is_empty() {
        tell_light(clients, at, (cells, skills_light(caster.skills())), count);
        changed = true;
    }
    if let Some(cloud) = acts.clouds.filter(|_| !clouds.is_empty()) {
        tell_clouds(clients, at, (cloud, count), clouds.into_iter().collect());
    }
    changed
}

/// Tells everyone on the level that `count` of `cloud` lie over `cells`.
fn tell_clouds(
    clients: &mut [Client],
    at: &Landing,
    (cloud, count): (Cloud, u32),
    cells: Vec<(i64, i64)>,
) {
    let millis = cloud.seconds() * 1000 * u64::from(count);
    let news = SpellNews::Clouds {
        cells,
        millis: millis.min(u64::from(u32::MAX)) as u32,
        density: cloud.density(count),
    };
    tell_level(clients, at.present, &ServerMessage::Spell(news));
}

/// How far a Light by a caster with `skills` reaches, in cells.
fn skills_light(skills: Option<&shared::skill::Skills>) -> u32 {
    let bonuses = utility_bonuses(LIT, 1, skills);
    shared::bonus::Totals::of(&bonuses).light()
}

/// Tells everyone on the level that `count` Lights lit `cells`, reaching
/// `reach` cells.
fn tell_light(
    clients: &mut [Client],
    at: &Landing,
    (cells, reach): (&[(i64, i64)], u32),
    count: u32,
) {
    let millis = LIGHT_SECONDS * 1000 * u64::from(count);
    let news = SpellNews::Light {
        cells: cells.to_vec(),
        reach,
        millis: millis.min(u64::from(u32::MAX)) as u32,
    };
    tell_level(clients, at.present, &ServerMessage::Spell(news));
}
