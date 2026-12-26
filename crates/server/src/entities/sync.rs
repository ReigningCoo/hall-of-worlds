//! Telling each client what it can see of mobs and other players.

use shared::hall;
use shared::livestock::Stage;
use shared::mob::{EntityLook, HealthSeen};
use shared::protocol::{ServerMessage, WORLD_MAP_SIGHT};
use shared::sheet::Feeling;
use shared::spot::{CELL_SPAN, Spot};
use std::collections::BTreeSet;

use super::tell::{Seen, tell};
use super::{Someone, everyone_playing, one_map};
use crate::ServerWorld;
use crate::combat::Harm;
use crate::connections::{Client, Phase};
use crate::hall::HALL_SIGHT;

/// Everyone playing who is in the Hall of Worlds, which all worlds share.
pub(crate) fn in_hall(clients: &mut [Client], tick: u64) -> Vec<Someone> {
    let mut everyone = everyone_playing(clients, tick);
    everyone.retain(|someone| someone.in_hall);
    everyone
}

/// Tells everyone playing in a world (`clients`) who has come into sight, moved
/// or gone, and lets go of levels nobody has been on for a while, once they have
/// settled. Those in the Hall see everyone there (`in_hall`), from any world.
pub(crate) fn sync(clients: &mut [Client], world: &mut ServerWorld, in_hall: &[Someone]) {
    let playing = |client: &&mut Client| client.phase == Phase::Playing;
    let mut everyone = everyone_playing(clients, world.action_clock.ticks());
    everyone.retain(|someone| !someone.in_hall);

    let in_use: BTreeSet<_> = everyone
        .iter()
        .filter_map(|someone| someone.level)
        .collect();
    super::let_go::let_go_of_levels(world, &in_use);

    // Abilities players began this tick join the mobs' (`acted`).
    for client in clients.iter_mut() {
        world.acted.append(&mut client.acted);
        let me = client.entity_id();
        (world.cast_news).extend(client.cast_news.drain(..).map(|news| (me, news)));
        (world.busy).extend(client.busy.drain(..).map(|(busy, ticks)| (me, busy, ticks)));
    }
    let width = world.width;
    // Whole game minutes, for mobs' ages (`Mob::stage`).
    let minutes = world.minutes().max(0.0) as u64;
    let tick = world.action_clock.ticks();
    let breathing = super::breath::being_drawn(world);
    for client in clients.iter_mut().filter(playing) {
        let here = client.visit.as_ref().map(|visit| visit.population());
        let me = client.character.world_position;
        let my_hall = client.character.hall.filter(|_| client.visit.is_none());
        let my_kind = client.inventory.creature;
        let detect = client.detect_monsters;
        // Only what is in the player's cone is told (`shared::facing`).
        let cone = client.cone();
        let ahead = |spot: Spot| cone.is_none_or(|cone| cone.sees(spot));
        let mut seen: Vec<Seen> = Vec::new();
        for someone in everyone.iter().chain(in_hall) {
            // In the wilderness, past the planet's seam where that is nearer.
            let near = match &client.visit {
                Some(visit) => visit.near_side(someone.spot),
                None => someone.spot,
            };
            let in_sight = someone.id != client.entity_id()
                && match (someone.level, here) {
                    (Some(theirs), Some(mine)) => one_map(theirs, mine),
                    (theirs, mine) => theirs == mine,
                }
                // Everyone in the inn's own rooms is in their own copy.
                && !crate::sites::hidden_in_own_room(someone.level, someone.position)
                && someone.in_hall == my_hall.is_some()
                && match (&mut client.visit, my_hall) {
                    (Some(visit), _) => {
                        let (x, y) = near.cell();
                        visit.can_see(x, y) && ahead(near)
                    }
                    (None, Some(at)) => {
                        hall_gap(at, someone.position) <= HALL_SIGHT && ahead(someone.spot)
                    }
                    (None, None) => world_gap(me, someone.position, width) <= WORLD_MAP_SIGHT,
                };
            if in_sight {
                // In the map's measure: units on levels and in the Hall.
                let (x, y) = match my_hall {
                    // Counted from where this client's `x` starts, the near
                    // way round.
                    Some(at) => {
                        let mine = at.cell().0;
                        let shown = mine + toward(mine, someone.position.0) - client.hall_origin;
                        let at = someone
                            .spot
                            .offset((shown - someone.position.0) * CELL_SPAN, 0);
                        (at.x, at.y)
                    }
                    None if here.is_some() => (near.x, near.y),
                    // The near side of the planet's seam from them.
                    None => near_side(me, someone.position, width),
                };
                let look = EntityLook {
                    id: someone.id,
                    kind: someone.look.0,
                    gender: someone.gender,
                    name: Some(someone.name.clone()).filter(|name| !name.is_empty()),
                    appearance: someone.look.1.clone(),
                    feeling: Feeling::None,
                    x,
                    y,
                    worn: someone.worn.clone(),
                    mark: someone.mark.clone(),
                    heading: someone.heading,
                    boss: None,
                    rank: None,
                    void: false,
                    stage: Stage::Adult,
                    light: someone.light,
                    never_trades: someone.never_trades,
                    sneaking: someone.sneaking,
                    title: None,
                    size: None,
                    flight: None,
                    asleep: false,
                    gripping: false,
                    companion: None,
                    health: someone.health,
                };
                seen.push((look, someone.speed));
            }
        }
        // Someone they escort, on the world map with them: for them alone.
        if let Some(escortee) = crate::quests::escort_on_world_map(client, world) {
            seen.push(escortee);
        }
        let me_id = client.entity_id();
        if let (Some(level), Some(visit)) = (here, &mut client.visit)
            && let Some(population) = world.populations.0.get(&level)
        {
            // A site's quest boss, as everyone sees it.
            let of_site = visit.poi().copied();
            let boss_look = |mob: &super::Mob| {
                let home = || world.pois.in_chunk(mob.home_chunk(level.0)?);
                let poi = of_site.or_else(home)?;
                Some(shared::mob::BossLook {
                    boss: shared::quest::boss_of(&poi),
                    tier: shared::quest::boss_tier(&poi),
                })
            };
            let mine = |mob: &&super::Mob| mob.seen_by.is_none_or(|id| id == me_id);
            for mob in population.mobs.iter().filter(mine) {
                if detect || (visit.can_see(mob.position.0, mob.position.1) && ahead(mob.spot)) {
                    let (x, y) = (mob.spot.x, mob.spot.y);
                    let look = EntityLook {
                        id: mob.id,
                        kind: mob.kind,
                        gender: mob.gender,
                        name: (mob.escort.as_ref().map(|escort| escort.name.clone()))
                            .or_else(|| mob.companion().map(|tie| tie.name.clone())),
                        appearance: mob.appearance.clone(),
                        feeling: mob.feeling_shown(my_kind, client.character_id.as_ref()),
                        x,
                        y,
                        worn: mob.shown.clone(),
                        mark: None,
                        heading: mob.heading,
                        rank: mob.boss,
                        boss: mob.is_quest_boss().then(|| boss_look(mob)).flatten(),
                        void: mob.void,
                        stage: mob.stage(minutes),
                        // Mobs carry no light: they have no darkness rule yet.
                        light: 0,
                        never_trades: false,
                        sneaking: mob.sneaking(),
                        title: mob.title.clone(),
                        size: mob.own_size(),
                        flight: mob.flight(),
                        asleep: mob.asleep(),
                        gripping: mob.gripping(tick),
                        companion: mob.companion().map(super::companion::Tie::look),
                        health: HealthSeen::of(&mob.vitals, mob.limits(), tick),
                    };
                    seen.push((look, mob.speed()));
                }
            }
        }
        let on_level = here.is_some() || my_hall.is_some();
        let newly_seen = tell(client, seen, &world.died, on_level);
        client.practise_seeing(newly_seen, world.action_clock.ticks());
        tell_harmed(client, &world.harmed);
        super::acted::tell_acted(client, &world.acted);
        super::acted::tell_casts(client, &world.cast_news);
        super::breath::tell_breaths(client, &breathing, tick);
        super::acted::tell_busy(client, &world.busy);
    }
    // Everyone who saw them die, was harmed or acted has been told.
    world.died.clear();
    world.harmed.clear();
    world.acted.clear();
    world.cast_news.clear();
    world.busy.clear();
    super::harmed_by::credit_kills(clients, world);
}

/// Tells a client of everyone it sees who was harmed, unless it was told
/// already (it struck the blow, or took it).
fn tell_harmed(client: &mut Client, harmed: &[Harm]) {
    let me = client.entity_id();
    for harm in harmed {
        if !harm.told.contains(&Some(me)) && client.seen_entities.contains_key(&harm.id) {
            client.link.send(&ServerMessage::Harmed {
                id: harm.id,
                harm: harm.harm,
                left: harm.left,
                struck: harm.struck,
                critical: harm.critical,
                kind: harm.how,
            });
        }
    }
}

/// How far east `to` is from `from` in the Hall, the near way round (west is
/// negative).
fn toward(from: i64, to: i64) -> i64 {
    let across = hall::wrap_x(to - from);
    if across > hall::HALL_LENGTH / 2 {
        across - hall::HALL_LENGTH
    } else {
        across
    }
}

/// How far apart two places in the Hall are, the near way round.
fn hall_gap(a: Spot, b: (i64, i64)) -> i64 {
    let a = a.cell();
    let across = hall::wrap_x(a.0 - b.0);
    across
        .min(hall::HALL_LENGTH - across)
        .max((a.1 - b.1).abs())
}

/// `at` on the world map as someone at `from` counts it: `x` brought the near
/// way round the planet, past the seam where that is nearer.
fn near_side(from: (i64, i64), at: (i64, i64), width: i64) -> (i64, i64) {
    let across = (at.0 - from.0 + width / 2).rem_euclid(width) - width / 2;
    (from.0 + across, at.1)
}

/// How far apart on the world map, the nearer way round the planet.
fn world_gap(a: (i64, i64), b: (i64, i64), width: i64) -> i64 {
    let dx = (a.0 - b.0).rem_euclid(width);
    dx.min(width - dx).max((a.1 - b.1).abs())
}

#[cfg(test)]
mod tests;
