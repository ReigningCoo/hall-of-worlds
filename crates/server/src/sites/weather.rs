//! The weather on levels (fog plan PR 3): each level's outdoor fog and lying
//! snow, from the weather at its place on the world map (a site's poi, a
//! wilderness block's middle), worked out once a game minute and on entering
//! a level, set on the players' levels and their mobs', and told to the
//! client (`ServerMessage::Weather`) when it changes. Mobs see and hear by it
//! through `shared::fog`'s rules. Fog Here (`DevFog`) lays thick fog on a
//! level whatever the weather, until used again. Never saved.

use std::collections::BTreeMap;

use shared::fog::FogDensity;
use shared::protocol::{LevelWeather, ServerMessage};
use shared::wilderness::{BLOCK_SIZE, SCALE};

use super::update_sight;
use crate::ServerWorld;
use crate::connections::{Client, Phase};
use crate::storage::SiteId;

/// Fog Here's fog: thick mist, about three cells of sight.
pub(crate) const FORCED_FOG: FogDensity = 80;

/// When levels' weather was last worked out, and where Fog Here is on.
#[derive(Default)]
pub(crate) struct LevelWeathers {
    /// The game minute it was last worked out in.
    minute: Option<i64>,
    /// Levels with Fog Here on.
    forced: BTreeMap<(SiteId, u32), FogDensity>,
}

/// Every tick: on a new game minute, every player's level's weather worked
/// out again; any player not told yet (just come onto a level) told now.
pub(crate) fn tell_weather(clients: &mut [Client], world: &mut ServerWorld) {
    let minute = world.minutes().floor() as i64;
    let new_minute = world.level_weather.minute != Some(minute);
    world.level_weather.minute = Some(minute);
    let mut worked_out = BTreeMap::new();
    let mut populations = BTreeMap::new();
    for client in clients.iter_mut() {
        let due = new_minute || client.told_weather.is_none();
        if client.phase != Phase::Playing || !due || super::inn::in_inn(client) {
            continue;
        }
        let point = point_of(client);
        let Some(visit) = &mut client.visit else {
            continue;
        };
        let place = visit.population();
        let mut weather = *worked_out
            .entry(point)
            .or_insert_with(|| level_weather(world, point));
        if let Some(&forced) = world.level_weather.forced.get(&place) {
            weather.fog = forced;
        }
        populations.insert(place, weather);
        let level = &mut visit.level.level;
        let changed = level.outdoor_fog() != weather.fog || level.snow_lies() != weather.snow_lies;
        level.set_outdoor_fog(weather.fog);
        level.set_snow_lies(weather.snow_lies);
        if client.told_weather != Some(weather) {
            client.told_weather = Some(weather);
            client.link.send(&ServerMessage::Weather(weather));
        }
        if changed {
            // Gone: noticed when its messages are next read.
            let _ = update_sight(client);
        }
    }
    for (place, weather) in populations {
        world
            .populations
            .set_weather(place, weather.fog, weather.snow_lies);
    }
}

/// Fog Here: thick fog on the outside cells of the player's level, or gone
/// again, told at once.
pub(crate) fn dev_fog(client: &mut Client, world: &mut ServerWorld) -> bool {
    let Some(visit) = &client.visit else {
        return true;
    };
    let forced = &mut world.level_weather.forced;
    let place = visit.population();
    if forced.remove(&place).is_none() {
        forced.insert(place, FORCED_FOG);
    }
    world.level_weather.minute = None;
    true
}

/// The weather a level's outside cells have at this world map point.
fn level_weather(world: &ServerWorld, point: (i64, i64)) -> LevelWeather {
    let outdoors = world.outdoors_at(point);
    LevelWeather {
        fog: outdoors.fog,
        snow_lies: outdoors.snow_lies,
        precipitates: outdoors.precipitates,
    }
}

/// Where on the world map a player's level is: in the wilderness the middle
/// of the block they are in, else the place they entered from.
fn point_of(client: &Client) -> (i64, i64) {
    match &client.visit {
        Some(visit) if visit.is_wilderness() => {
            let (x, y) = visit.position();
            let middle = |cell: i64| cell.div_euclid(BLOCK_SIZE) * BLOCK_SIZE + BLOCK_SIZE / 2;
            (middle(x).div_euclid(SCALE), middle(y).div_euclid(SCALE))
        }
        _ => client.world_position(),
    }
}

#[cfg(test)]
mod tests;
