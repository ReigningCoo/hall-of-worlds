//! Running every mob each tick.

use shared::dungeon::line_is_clear;

use super::archer::MobShot;
use super::choice::{choose, others_of, with_fire};
use super::doors::{Opened, close_behind, open_doors, way_level};
use super::escortee::mind_escort;
use super::fight::{MobBlow, mob_turn};
use super::foes::with_mobs;
use super::mob_blows::{sort_blows, strike_mob};
use super::noise::{Made, Overheard, made_here};
use super::on_ground::on_ground;
use super::territory::mind_territory;
use super::tracking::track;
use super::{Doing, Maps, Population, Spot, Taken, act, cross, everyone_playing};
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

/// How often old scent marks are thrown away, in ticks: every 10 seconds.
const SWEEP_EVERY: u64 = 200;

/// How often someone searching makes a sound standing still, in ticks: a tap
/// a second, as loud as their steps.
const TAP_EVERY: u64 = shared::energy::ACTION_TICKS_PER_SECOND as u64;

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
    let everyone = everyone_playing(clients);
    super::inn_folk::mind_inn_folk(world, &everyone, tick);
    let fires = super::choice::fires_by_place(clients, world);
    let lying = super::desire::lying_by_place(world);
    let mut reached = Vec::new();
    let behaviours = world.populations.1.clone();
    let mut crossings = Vec::new();
    let mut blows: Vec<MobBlow> = Vec::new();
    let mut shots: Vec<((SiteId, u32), MobShot)> = Vec::new();
    // Shots loosed before fly on, meeting whoever is in their way.
    crate::connections::fly_mob_shots(clients, world);
    let mut on_mobs = Vec::new();
    let mut opened: Vec<Opened> = Vec::new();
    let mut unheard = Vec::new();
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
            .map(|someone| Spot {
                id: someone.id,
                character: someone.character,
                kind: someone.look.0,
                position: someone.position,
                at: someone.spot,
                scent: someone.scent,
                member: None,
            })
            .collect();
        let Population {
            mobs,
            level,
            relief,
            doors,
            due,
            scents,
            last_at,
            noises: kept,
            ..
        } = population;

        // Players leave scent on the cells they step off, and are heard
        // stepping into another; searching, standing still, a tap a second
        // (hidden pois plan PR 3).
        let mut steps = Vec::new();
        for spot in &spots {
            if let Some((was_at, _)) = last_at.insert(spot.id, (spot.position, spot.scent)) {
                scents.walked(spot.id, was_at, spot.position, spot.scent, tick);
                let someone = here().find(|someone| someone.id == spot.id);
                let tapping = tick.is_multiple_of(TAP_EVERY);
                if let Some(someone) = someone
                    && (was_at != spot.position || (tapping && someone.footsteps.searching))
                {
                    let feet = someone.footsteps;
                    steps.push(Made {
                        noise: shared::noise::Noise::footsteps(spot.at, feet),
                        by: Some(spot.id),
                        sneaker: feet.sneaking.then_some(spot.id),
                    });
                }
            }
        }
        last_at.retain(|id, _| spots.iter().any(|spot| spot.id == *id));
        if tick.is_multiple_of(SWEEP_EVERY) {
            scents.sweep(tick);
        }

        // Those at rest turn to noises they hear.
        let fighting: Vec<_> = here()
            .filter_map(|someone| Some((someone.spot, someone.fighting?)))
            .collect();
        let made = made_here(std::mem::take(kept), &fighting, mobs, steps);
        let mut overheard = Overheard::of(&made);
        let fires_here = fires.get(&place).map_or(&[][..], Vec::as_slice);
        let lying_here = lying.get(&place).map_or(&[][..], Vec::as_slice);
        // Every mob's choice from where everyone stands now, before any moves.
        let others = others_of(mobs);
        // Mobs see, and may fight, other mobs too (mob behaviour plan PR 4).
        let mut creatures = with_mobs(&spots, mobs);
        for mob in mobs.iter_mut().filter(|mob| !mob.still) {
            mob.thaw(tick);
            // One escorted only keeps near its quester (`escortee`); the
            // inn's folk are minded by the inn (`mind_inn_folk`).
            if mob.peaceful() {
                if mind_escort(mob, &spots) {
                    due.insert((mob.energy.ready_at(tick, mob.speed), mob.id));
                }
                continue;
            }
            let at_rest = mob.doing == Doing::Idle;
            let woke = mob.listen(level, &made, (&others, &*behaviours), tick, &mut overheard);
            if woke && at_rest {
                due.insert((mob.energy.ready_at(tick, mob.speed), mob.id));
            }
            mind_territory(mob, level, &spots, tick);
            mob.ways.set(behaviours.of(mob.kind));
            mob.find_foes(&others, &behaviours);
            mob.look_round(level, &creatures, tick);
            let (chosen, scores) = choose(
                mob,
                level,
                &creatures,
                (&others, fires_here, lying_here),
                &behaviours,
                tick,
            );
            if !scores.options.is_empty() {
                mob.scores = scores;
            }
            if let Some(doing) = chosen {
                let at_rest = mob.doing == Doing::Idle;
                // Seeing someone ends looking into a noise: its choices take over.
                mob.doing = doing;
                mob.target = doing.target();
                if at_rest {
                    due.insert((mob.energy.ready_at(tick, mob.speed), mob.id));
                }
            }
        }
        unheard.extend(overheard.unheard(&made));
        // Hunters join their band's hunts or pick one up by scent.
        super::hunt::hunt(mobs, level, (scents, &behaviours), tick, due);

        let mut taken: Taken = standing.iter().copied().collect();
        taken.extend(mobs.iter().map(|mob| mob.position));
        let mut maps = Maps::default();
        let first_blow = blows.len();
        let mut shot_here = Vec::new();
        while let Some(&(when, id)) = due.first() {
            if when > tick {
                break;
            }
            due.remove(&(when, id));
            let Some(mob) = mobs.iter_mut().find(|mob| mob.id == id) else {
                continue;
            };
            // Developer tools' Still: whatever happened, it does nothing.
            if mob.still {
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
            // One that fears fire steps no nearer one.
            let feared = match mob.ways.fears_fire {
                true => with_fire(&taken, mob.position, fires_here),
                false => None,
            };
            let taken_now = feared.as_ref().unwrap_or(&taken);
            let ground = (&*level, relief.as_ref());
            let fighting = match mob.peaceful() {
                true => None,
                false => mob_turn(
                    mob,
                    ground,
                    &creatures,
                    (tick, taken_now),
                    (&mut blows, &mut shot_here),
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
            // Slower up and down hills and through shallows.
            let cost = match crossing {
                None => on_ground(level, relief.as_ref(), (was_spot, mob.spot), cost),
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
            taken.remove(&was_at);
            taken.insert(mob.position);
            let through = (&taken, &mut opened);
            close_behind(mob, level, doors.as_ref(), (was_at, place), through);
            mob.energy.spend(tick, mob.speed, cost);
            mob.target = mob.doing.target();
            if mob.doing.gave_up() {
                mob.harmed_by.clear();
            }
            if let Some(crossing) = crossing {
                crossings.push(crossing);
            } else if mob.doing != Doing::Idle {
                // At least the next tick, so one turn can't run for ever here.
                due.insert((mob.next_due(tick), id));
            }
        }
        shots.extend(shot_here.into_iter().map(|shot| (place, shot)));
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
    super::desire::take_up(world, reached, &behaviours);
    // Archers' swaps between what they shoot with and their sidearm.
    super::archer::make_swaps(world, tick);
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
        crate::sites::mob_opened(world, door);
    }
    crate::connections::loose_mob_shots(world, shots);
    crate::connections::take_mob_blows(clients, world, blows, tick);
    super::tell_alerts(clients, world);
}
