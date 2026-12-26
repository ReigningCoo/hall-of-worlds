//! Running every mob each tick.

use shared::dungeon::line_is_clear;

use super::archer::MobShot;
use super::brain::{Brains, wellbeing_of};
use super::choice::{CastTurn, kept_of, others_of, start_casts, with_fire};
use super::doors::{Opened, close_behind, open_doors, way_level};
use super::entangle::own_traps::keeping_off;
use super::fight::{MobBlow, mob_turn};
use super::flounder::{out_of_depth, to_the_side};
use super::foes::with_mobs;
use super::heard::{Here, tell_heard};
use super::mob_blows::{sort_blows, strike_mob};
use super::noise::{Overheard, begun_by_players, made_here};
use super::on_ground::on_ground;
use super::think::{Around, Before, mind_mobs};
use super::tracking::track;
use super::{Doing, Maps, Population, Spot, Taken, act, cross, everyone_playing};
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

/// Lets each level's mobs do what they are doing, as far as they have the energy.
pub(crate) fn run_mobs(clients: &mut [Client], world: &mut ServerWorld) {
    // Developer tools' Freeze Mobs.
    if world.mobs_frozen {
        return;
    }
    let tick = world.action_clock.ticks();
    // Spells' poison harms before anyone acts.
    super::poison_mobs(world, tick);
    // So do bleeding wounds (combat feedback plan PR 5).
    super::bleed_mobs(world, tick);
    let everyone = everyone_playing(clients, tick);
    let begun = begun_by_players(clients);
    let players_hurt = super::choice::players_hurt(clients, tick);
    super::inn_folk::mind_inn_folk(world, &everyone, tick);
    let fires = super::choice::fires_by_place(clients, world);
    let lying = super::desire::lying_by_place(world);
    let mut reached = Vec::new();
    let behaviours = world.populations.1.clone();
    let (grimoire, casting) = (world.populations.5.clone(), world.populations.4.casters());
    // The arena's brains, when it is trying some out (`crate::arena`).
    let trying = world.populations.6.clone();
    let brains = trying.as_deref().unwrap_or(Brains::built_in());
    let mut casts = Vec::new();
    let mut crossings = Vec::new();
    let mut blows: Vec<MobBlow> = Vec::new();
    let mut shots: Vec<((SiteId, u32), MobShot)> = Vec::new();
    // Shots loosed before fly on, meeting whoever is in their way.
    crate::connections::fly_mob_shots(clients, world);
    let mut on_mobs = Vec::new();
    let mut opened: Vec<Opened> = Vec::new();
    let mut unheard = Vec::new();
    // What each site level's denizens know of its traps (traps plan PR 9).
    let own_traps = crate::sites::traps::denizen_traps(world, clients);
    for (&place, population) in &mut world.populations.0 {
        let here = || {
            everyone
                .iter()
                .filter(|someone| someone.level == Some(place))
        };
        // Those in god mode still stand somewhere and can see, but aren't noticed.
        let standing: Vec<(i64, i64)> = here().map(|someone| someone.position).collect();
        let spots: Vec<Spot> = here()
            .filter(|someone| !someone.god_mode)
            .map(Spot::of_player)
            .collect();
        let Population {
            mobs,
            level,
            relief,
            doors,
            due,
            scents,
            last_at,
            noises,
            sounds,
            hives,
            ..
        } = population;

        // Players leave scent and are heard stepping (`steps.rs`).
        let here_now: Vec<_> = here().collect();
        let steps = super::steps::players_steps((&spots, &here_now, level), last_at, scents, tick);

        // Those at rest turn to noises they hear.
        let begun_here = begun.iter().filter(|(at, _)| *at == place);
        let begun_here = begun_here.map(|&(_, noise)| noise);
        let made = made_here(std::mem::take(noises), begun_here, mobs, steps);
        // Players hear what they can't see (`heard`).
        let heard = Here::new(place, level, mobs, &everyone);
        tell_heard(clients, &heard, &made, &std::mem::take(sounds));
        let mut overheard = Overheard::of(&made);
        let fires_here = fires.get(&place).map_or(&[][..], Vec::as_slice);
        let lying_here = lying.get(&place).map_or(&[][..], Vec::as_slice);
        // Every mob's choice from where everyone stands now, before any moves.
        let others = others_of(mobs);
        // Mobs see, and may fight, other mobs too (mob behaviour plan PR 4).
        let mut creatures = with_mobs(&spots, mobs);
        let wellbeing = wellbeing_of(mobs, tick);
        let around = Around {
            level,
            made: &made,
            others: &others,
            spots: &spots,
            creatures: &creatures,
            standing: &standing,
            fires: fires_here,
            lying: lying_here,
            behaviours: &behaviours,
            grimoire: &grimoire,
            wellbeing: &wellbeing,
            brains,
        };
        // Every mob senses; those due think (`think`).
        mind_mobs(mobs, due, (&around, hives), &mut overheard, tick);
        unheard.extend(overheard.unheard(&made));
        // Hunters join their band's hunts or pick one up by scent.
        super::hunt::hunt(mobs, level, (scents, &behaviours), tick, due);

        let mut taken: Taken = standing.iter().copied().collect();
        taken.extend(mobs.iter().map(|mob| mob.position));
        // Nobody steps into a lit fire (`sites::Burning`).
        let burning = world.burning.cells.get(&place).cloned().unwrap_or_default();
        taken.extend(&burning);
        let mut maps = Maps::round(burning);
        let first_blow = blows.len();
        let mut shot_here = Vec::new();
        let (kept, mut asks) = (kept_of(mobs, tick), Vec::new());
        let mut cast = CastTurn::new(
            (&grimoire, &behaviours),
            (&casting, &kept, &players_hurt),
            &mut asks,
        );
        while let Some(&(when, id)) = due.first() {
            if when > tick {
                break;
            }
            due.remove(&(when, id));
            let Some(mob) = mobs.iter_mut().find(|mob| mob.id == id) else {
                continue;
            };
            // Developer tools' Still, or a companion knocked out: whatever
            // happened, it does nothing.
            if mob.still || mob.knocked_out() {
                mob.doing = Doing::Idle;
                mob.target = None;
                continue;
            }
            let mut crossing = None;
            let seen = |cell| {
                standing
                    .iter()
                    .any(|&spot| line_is_clear(level, spot, cell))
            };
            let was_at = mob.position;
            let was_spot = mob.spot;
            let before = Before::of(mob);
            // One that fears fire steps no nearer one.
            let feared = match mob.ways.fears_fire {
                true => with_fire(&taken, mob.position, fires_here),
                false => None,
            };
            // Denizens keep off their own traps.
            let traps = own_traps.get(&place);
            let feared = keeping_off(mob, (traps, &*level), (&taken, feared), &mut maps);
            let taken_now = feared.as_ref().unwrap_or(&taken);
            let ground = (&*level, relief.as_ref());
            // One the ice thawed under makes for the side first.
            let fighting = match to_the_side(mob, level, taken_now) {
                Some(cost) => Some(cost),
                None if mob.peaceful() => None,
                None => mob_turn(
                    mob,
                    ground,
                    &creatures,
                    (tick, taken_now),
                    (&mut blows, &mut shot_here, &mut cast),
                ),
            };
            let cost = if let Some(cost) = fighting {
                cost
            } else if matches!(mob.doing, Doing::Tracking { .. }) {
                track(
                    mob,
                    way_level(mob, level, doors.as_ref()),
                    &creatures,
                    scents,
                    taken_now,
                    tick,
                )
            } else {
                act(
                    mob,
                    way_level(mob, level, doors.as_ref()),
                    &creatures,
                    &mut maps,
                    tick,
                    seen,
                    &mut crossing,
                    taken_now,
                    place,
                )
            };
            // A companion never takes stairs itself: it is brought along
            // with its owner (`crate::companions`).
            if mob.companion().is_some() {
                crossing = None;
            }
            // Slower up and down hills and through shallows.
            let cost = match crossing {
                None => {
                    let paddles = shared::swim::paddles(mob.kind);
                    let moved = (was_spot, mob.spot);
                    on_ground(level, relief.as_ref(), moved, (cost, paddles))
                }
                Some(_) => cost,
            };
            // One with hands that came to a closed door opens it instead.
            open_doors(mob, level, doors, (was_spot, place), &mut opened);
            mob.turn_after(was_spot, &creatures);
            super::desire::reached(mob, place, tick, &mut reached);
            // Others see it where it now stands.
            if let Some(me) = creatures.iter_mut().find(|one| one.id == mob.id) {
                (me.position, me.at) = (mob.position, mob.spot);
            }
            // Mobs leave scent too.
            scents.walked(mob.id, was_at, mob.position, mob.scent, tick);
            mob.pacing.turn_ended(was_at, mob.position);
            maps.left(&mut taken, was_at);
            taken.insert(mob.position);
            let through = (&taken, &mut opened);
            close_behind(mob, level, doors.as_ref(), (was_at, place), through);
            // Companions are heard stepping, paced and quieter sneaking.
            let cost =
                super::steps::companion_moved((mob, level), (was_at, was_spot), cost, noises);
            mob.energy.spend(tick, mob.speed, cost);
            mob.target = mob.doing.target();
            before.after(mob);
            if mob.doing.gave_up() {
                mob.harmed_by.clear();
            }
            if let Some(crossing) = crossing {
                crossings.push(crossing);
            } else if mob.doing != Doing::Idle || out_of_depth(mob, level) {
                // At least the next tick, so one turn can't run for ever here.
                due.insert((mob.next_due(tick), id));
            }
        }
        shots.extend(shot_here.into_iter().map(|shot| (place, shot)));
        casts.extend(asks.into_iter().map(|ask| (place, ask)));
        // Blows on other mobs land once every level has had its turn.
        sort_blows(place, &creatures, (&mut blows, first_blow), &mut on_mobs);
    }
    // Mobs opening doors are heard next tick.
    for door in &opened {
        let at = shared::spot::Spot::middle_of(door.at);
        super::make_noise(world, door.place, shared::noise::Source::Door, at);
    }
    // Sneaking past a mob that could have heard practises Sneaking.
    for client in clients.iter_mut() {
        if unheard.contains(&client.entity_id()) {
            client.practise_unheard(tick);
        }
    }
    super::desire::take_up(world, reached, (&behaviours, &grimoire), tick);
    // Archers' swaps between what they shoot with and their sidearm.
    super::archer::make_swaps(world, tick);
    // Mobs' empty bottles back in their gear.
    super::choice::make_drinks(world, tick);
    // Everyone who sees them sees mobs begin their blows (`acted`).
    let begun = on_mobs.iter().map(|(_, blow)| blow).chain(&blows);
    world.acted.extend(begun.filter_map(super::Acted::of_mob));
    for (place, blow) in on_mobs {
        strike_mob(world, place, blow, tick);
    }
    for crossing in crossings {
        cross(&mut world.populations, crossing, tick, &everyone);
    }
    for door in opened {
        // A stranger opening a trapped door sets it off (traps plan PR 9).
        let stranger = door.stranger.map(|mob| (door.place, door.at, mob));
        crate::sites::mob_opened(world, door);
        if let Some(opened) = stranger {
            crate::sites::traps::opened_by_mob(world, clients, opened);
        }
    }
    crate::connections::loose_mob_shots(world, shots);
    start_casts(world, casts);
    crate::connections::take_mob_blows(clients, world, blows, tick);
    // Flyers rise, swoop and land (Bestiary plan PR 17).
    super::flight::roost_all(world);
    super::flight::fly_all(world, tick);
    // Floating eyes' gazes hold whoever they look at (Bestiary plan PR 16).
    super::gaze::gaze_all(clients, world, tick);
    super::tell_alerts(clients, world);
}
