//! Mobs' shots in flight (ranged weapons plan PR 9), kept with their world's
//! mobs (`MobShots`, `Populations`): each one loosed (`entities::archer`) takes its arrow out of
//! what the mob carries, is heard, and flies as players' shots do
//! (`fly.rs`), told to the level, meeting the first creature in its way (its
//! shooter never). A player it meets is harmed through their armour
//! (`on_player.rs`), a mob as by a player's shot; what is left of it stays
//! in a mob or falls, as `stop.rs` says. No coming back, lines or catching:
//! mobs only shoot. Arrow traps' shots fly with them (`trap.rs`).

use shared::behaviour::Member;
use shared::creature::CreatureKind;
use shared::noise::Source;
use shared::protocol::{ServerMessage, ShotId, ShotNews};
use shared::ranged::{Ending, Stop, pierces_shields};
use shared::sheet::Attributes;

use super::fly::{Present, present, tell};
use super::on_player::shot_player;
use super::stop::land;
use super::{InFlight, Way};
use crate::connections::Client;
use crate::entities::{
    MobShot, Shooter, ShotOnMob, make_noise, pierce_mob, shoot_mob, take_mob_ammo,
};
use crate::ids::new_id;
use crate::storage::SiteId;
use crate::{ServerWorld, TICKS_PER_SECOND};

/// A world's mobs' shots in flight.
#[derive(Clone, Debug, Default)]
pub(crate) struct MobShots {
    pub(super) flying: Vec<MobFlight>,
    /// Shots loosed so far, numbering the next (`ShotId`).
    pub(super) shots: u32,
}

/// One mob's shot flying, with what the shooter was like as it left (a
/// trap's: a median person, no race or band).
#[derive(Clone, Debug)]
pub(super) struct MobFlight {
    pub(super) flight: InFlight,
    pub(super) kind: CreatureKind,
    pub(super) attributes: Attributes,
    /// A hireling's skill sheet (companions' home plan PR 4).
    pub(super) skills: Option<Box<shared::skill::Skills>>,
    pub(super) member: Option<Member>,
}

/// Mobs' shots loosed this tick (`entities::run_mobs`), each on its
/// population's `place`, start flying from the next.
pub(crate) fn loose_mob_shots(world: &mut ServerWorld, shots: Vec<((SiteId, u32), MobShot)>) {
    let tick = world.action_clock.ticks();
    for (place, shot) in shots {
        let item = take_mob_ammo(world, place, shot.mob, shot.stack).unwrap_or_else(|| {
            // One never kept carries nothing saved: one like it, all the same.
            let mut item = shot.item.clone();
            item.id = new_id();
            item
        });
        make_noise(world, place, Source::Shot, shot.flight.from);
        // The wilderness's live areas are all on its one level.
        let here = match place.0 {
            SiteId::Wilderness => 0,
            _ => place.1,
        };
        let shots = &mut world.populations.2;
        let id = ShotId {
            shooter: shot.mob,
            number: shots.shots,
        };
        shots.shots = shots.shots.wrapping_add(1);
        shots.flying.push(MobFlight {
            flight: InFlight {
                id,
                flight: shot.flight,
                item,
                shot: shot.shot,
                world: None,
                place,
                here,
                ground: place.0,
                launched: tick,
                along: 0,
                told: false,
                way: Way::Out,
            },
            kind: shot.kind,
            attributes: shot.attributes,
            skills: shot.skills,
            member: Some(shot.member),
        });
    }
}

/// Flies `world`'s mobs' shots on, `clients` being everyone in it.
pub(crate) fn fly_mob_shots(clients: &mut [Client], world: &mut ServerWorld) {
    let on = clients.first().and_then(|client| client.world);
    let tick = world.action_clock.ticks();
    let mut flying = std::mem::take(&mut world.populations.2.flying);
    flying.retain_mut(|shot| {
        let present = present(clients, world, on, shot.flight.place);
        let flight = &mut shot.flight;
        if !flight.told {
            let news = ShotNews::Flying {
                id: flight.id,
                flight: flight.flight,
                item: Box::new(flight.item.clone()),
            };
            tell(clients, &present, &ServerMessage::Shot(news));
            flight.told = true;
            return true;
        }
        let millis = tick.saturating_sub(flight.launched) * 1000 / TICKS_PER_SECOND as u64;
        let along = flight.flight.along_after(millis);
        let except = present.ids.iter().position(|id| *id == flight.id.shooter);
        match (flight.flight).meets((flight.along, along), &present.bodies, except) {
            Some((along, index)) => meet(clients, world, (shot, &present), (along, index)),
            None if along >= flight.flight.length => {
                let stop = match flight.flight.ending {
                    Ending::Wall => Stop::Wall,
                    Ending::Floor | Ending::Back => Stop::Floor,
                };
                let to = flight.flight.to;
                land(clients, world, (flight, &present), (to, None), (stop, None));
            }
            None => {
                flight.along = along;
                return true;
            }
        }
        false
    });
    flying.append(&mut world.populations.2.flying);
    world.populations.2.flying = flying;
}

/// `shot` met `present`'s creature `index` `along` units into its flight:
/// harmed, and what is left of the shot stays in it or falls.
fn meet(
    clients: &mut [Client],
    world: &mut ServerWorld,
    (shot, present): (&MobFlight, &Present),
    (along, index): (u64, usize),
) {
    let flight = &shot.flight;
    let at = flight.flight.at(along);
    let id = present.ids[index];
    let tick = world.action_clock.ticks();
    let shooter = (
        flight.id.shooter,
        shot.kind,
        &shot.attributes,
        shot.skills.as_deref(),
    );
    if let Some(player) = present.players[index] {
        let stop = shot_player(&mut clients[player], world, (flight, shooter), tick);
        land(
            clients,
            world,
            (flight, present),
            (at, Some(id)),
            (stop, None),
        );
        return;
    }
    let mut fighter = shared::combat::Fighter::mob(
        shot.kind,
        &shot.attributes,
        shared::combat::Wielded::of(&shared::item::Inventory::default()),
        &[],
        shared::combat::Guard::NONE,
    );
    fighter.skills = shot.skills.as_deref();
    let by = Shooter {
        id: flight.id.shooter,
        position: flight.flight.from.cell(),
        fighter,
        shot: flight.shot,
        from: flight.flight.from,
        member: shot.member,
    };
    let landed = shoot_mob(world, (flight.place, flight.here), id, by, tick);
    // A hireling's shot that met someone practises its skill (PR 4).
    let practice = (shared::combat::PRACTICE_PER_BLOW, tick);
    world.practise_mob(
        (flight.place, flight.id.shooter),
        flight.shot.skill,
        practice,
    );
    let (on, stop, into) = match landed {
        Some(ShotOnMob {
            blocked: true,
            placed,
            ..
        }) => {
            if !placed && pierces_shields(&flight.item) {
                pierce_mob(world, flight.place, id, tick);
            }
            (Some(id), Stop::Armour, None)
        }
        Some(ShotOnMob { hit, armour, .. }) => {
            let stop = if armour { Stop::Armour } else { Stop::Flesh };
            (Some(id), stop, (hit.left > 0).then_some(id))
        }
        None => (None, Stop::Floor, None),
    };
    land(clients, world, (flight, present), (at, on), (stop, into));
}
