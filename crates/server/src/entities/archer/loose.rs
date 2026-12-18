//! An archer's wind-up over: the shot leaves at its enemy if it is still
//! there, off by the spread (`ranged::spread`, `deviate`), from where the
//! mob stands at its height, and is handed to the server's flights
//! (`MobShot`); else it fizzles.

use shared::behaviour::Member;
use shared::combat::{Body, Shot, skill_percent};
use shared::creature::CreatureKind;
use shared::dungeon::Level;
use shared::facing::Heading;
use shared::id::Id;
use shared::item::Item;
use shared::ranged::{Flight, deviate, loose, spread};
use shared::relief::Relief;
use shared::rng::Seed;
use shared::sheet::Attributes;

use super::super::fight::MobBlow;
use super::super::gear::record_of;
use super::super::{Mob, Spot};
use crate::ServerWorld;
use crate::ids::new_id;
use crate::storage::SiteId;

/// A shot a mob has loosed, for the server's flights to fly.
#[derive(Clone, Debug)]
pub(crate) struct MobShot {
    pub mob: Id,
    pub kind: CreatureKind,
    pub attributes: Attributes,
    /// A hireling's skill sheet (companions' home plan PR 4): what its shot
    /// lands by.
    pub skills: Option<Box<shared::skill::Skills>>,
    pub member: Member,
    /// The stack it comes from in what the mob carries, and one of it.
    pub stack: Id,
    pub item: Item,
    pub flight: Flight,
    pub shot: Shot,
}

/// `mob`'s shot at `target` leaves, into `shots`, or fizzles (told in
/// `blows`): `target` gone from `spots`, nothing left to shoot, or no way
/// to aim.
pub(in super::super) fn loose_shot(
    mob: &mut Mob,
    (level, relief): (&Level, Option<&Relief>),
    (spots, target, tick): (&[Spot], Id, u64),
    shots: &mut Vec<MobShot>,
    blows: &mut Vec<MobBlow>,
) {
    let made = spots
        .iter()
        .find(|spot| spot.id == target)
        .and_then(|spot| shot_at(mob, (level, relief), spot, tick));
    blows.push(match made {
        Some(shot) => {
            shots.push(shot);
            MobBlow::Loosed {
                mob: mob.id,
                target,
            }
        }
        None => MobBlow::Fizzled {
            mob: mob.id,
            target,
        },
    });
}

/// The shot leaving `mob` at `spot`, one fewer left to it.
fn shot_at(
    mob: &mut Mob,
    (level, relief): (&Level, Option<&Relief>),
    spot: &Spot,
    tick: u64,
) -> Option<MobShot> {
    let attributes = *mob.spells.attributes().unwrap_or(&mob.attributes);
    let me = Body::on(relief, mob.spot, mob.size());
    let (id, kind, member) = (mob.id, mob.kind, mob.member());
    let skills = mob.sheet().cloned().map(Box::new);
    let archery = mob.archery.as_mut().filter(|archery| archery.ready())?;
    let held = archery.held()?;
    let quiver = archery.quiver.as_ref()?;
    let ammo = quiver.ammo.ammo();
    let loosed = loose(&held, ammo, attributes.strength)?;
    let accuracy = ammo.map_or(100, |ammo| ammo.accuracy_percent());
    // A hireling aims by its skill with what it holds (PR 4); other mobs from
    // the floor.
    let skill = (skills.as_deref())
        .zip(held.skill())
        .map_or(0, |(sheet, id)| skill_percent(sheet.value(id)));
    let spread = spread(&held, skill, attributes.perception, accuracy);
    let aimed = Heading::towards(me.at, spot.at)?;
    let (a, b) = id.0.as_u64_pair();
    let seed = Seed::new(tick).derive("mob shot").at(&[a as i64, b as i64]);
    let heading = deviate(aimed, spread, &mut Seed::new(seed).rng());
    let flight = Flight::new(
        level,
        (me.at, me.height),
        heading,
        &loosed.launch,
        loosed.cap,
    );
    let (stack, mut item) = (quiver.stack, quiver.ammo.clone());
    archery.left -= 1;
    item.count = 1;
    Some(MobShot {
        mob: id,
        kind,
        attributes,
        skills,
        member,
        stack,
        item,
        flight,
        shot: loosed.shot,
    })
}

/// Takes one of `stack` out of what mob `mob` on `place` carries, for its
/// shot: `None` if it isn't there (gone, or one never kept).
pub(crate) fn take_mob_ammo(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    stack: Id,
) -> Option<Item> {
    let population = world.populations.0.get(&place)?;
    let one = population.mobs.iter().find(|one| one.id == mob)?;
    let keep = (one.id, one.home_level, one.home);
    let site = one.kept_with(place.0);
    // A companion's gear is its own (companions plan PR 13).
    // Its ammunition is counted on the mob already, so no regear.
    if let Some(gear) = world.companion_gear_mut(place, mob) {
        return gear.take_one(stack, &mut new_id);
    }
    let gear = record_of(world, site, keep).gear.as_mut()?;
    gear.take_one(stack, &mut new_id)
}
