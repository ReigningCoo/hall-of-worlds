//! A mob as a spell's caster (mob combat abilities plan PR 4): what the
//! casting pipeline (`connections::cast`) needs to know of it, how it sees
//! everyone about (`Side`: kin and allies friends, enemies and whoever it
//! fights enemies; a player an enemy when it is unfriendly to them), and its
//! Mana spent and given back from `Mob::vitals`.

use shared::behaviour::{Member, Relation};
use shared::creature::CreatureKind;
use shared::facing::Heading;
use shared::id::Id;
use shared::protocol::CharacterId;
use shared::sheet::{Attributes, Feeling};
use shared::spell::Side;
use shared::spot::Spot;
use shared::vitals::{Points, Vital};

use super::Mob;
use crate::ServerWorld;
use crate::storage::SiteId;

/// What a caster mob is like now.
#[derive(Clone, Debug)]
#[cfg_attr(not(test), allow(dead_code, reason = "read as a spell begins"))]
pub(crate) struct MobCaster {
    pub kind: CreatureKind,
    /// Its attributes with a Blessing's or Weakness's.
    pub attributes: Attributes,
    pub heading: Heading,
    pub spot: Spot,
    pub member: Member,
    pub speed: u32,
    /// Its Mana now.
    pub mana: Points,
}

/// The mob `id` on `place` as a caster, if it is there.
pub(crate) fn mob_caster(world: &ServerWorld, place: (SiteId, u32), id: Id) -> Option<MobCaster> {
    let tick = world.action_clock.ticks();
    let one = find(world, place, id)?;
    Some(MobCaster {
        kind: one.kind,
        attributes: *one.spells.attributes().unwrap_or(&one.attributes),
        heading: one.heading,
        spot: one.spot,
        member: one.member(),
        speed: one.speed(),
        mana: one.vitals.at(Vital::Mana, one.limits(), tick),
    })
}

/// Whether the mob `caster` is unfriendly to the player `player` of `kind`,
/// so its spells take them for an enemy.
pub(crate) fn mob_unfriendly_to(
    world: &ServerWorld,
    place: (SiteId, u32),
    caster: Id,
    (kind, player): (CreatureKind, Id),
) -> bool {
    find(world, place, caster).is_some_and(|one| {
        one.feeling_shown(kind, Some(&CharacterId(player))) == Feeling::Unfriendly
    })
}

/// How the mob `caster` sees `other` on its level: its kin and allies are
/// friends, its band's enemies and whoever it fights or fights it enemies,
/// everyone else neutral.
pub(super) fn side_to(world: &ServerWorld, caster: &Mob, other: &Mob) -> Side {
    if other.id == caster.id {
        return Side::Caster;
    }
    let fighting = caster.target == Some(other.id) || other.target == Some(caster.id);
    // Companions of one group are friends (`companion`).
    let owner = other.companion().map(|tie| tie.owner);
    if !fighting && owner.is_some_and(|owner| caster.sides_with(owner)) {
        return Side::Friend;
    }
    match world
        .populations
        .1
        .relation(caster.member(), other.member())
    {
        Relation::Kin | Relation::Ally if !fighting => Side::Friend,
        Relation::Enemy => Side::Enemy,
        _ if fighting => Side::Enemy,
        _ => Side::Neutral,
    }
}

/// The mob `id` turns to face `to`.
pub(crate) fn turn_mob_to(world: &mut ServerWorld, place: (SiteId, u32), id: Id, to: Spot) {
    if let Some(one) = find_mut(world, place, id) {
        one.face(to);
    }
}

/// The mob `id` spends `cost` Mana: whether it had that much.
pub(crate) fn spend_mob_mana(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    id: Id,
    cost: Points,
) -> bool {
    let tick = world.action_clock.ticks();
    let Some(one) = find_mut(world, place, id) else {
        return false;
    };
    let limits = one.limits();
    one.vitals.spend_mana(cost, limits, tick, 0)
}

/// The mob `id` is given `amount` Mana, never past its most (Mana drained
/// by its spell coming back).
pub(crate) fn restore_mob_mana(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    id: Id,
    amount: Points,
) {
    let tick = world.action_clock.ticks();
    if let Some(one) = find_mut(world, place, id) {
        let limits = one.limits();
        one.vitals.restore(Vital::Mana, amount, limits, tick);
    }
}

fn find(world: &ServerWorld, place: (SiteId, u32), id: Id) -> Option<&Mob> {
    let population = world.populations.0.get(&place)?;
    population.mobs.iter().find(|one| one.id == id)
}

fn find_mut(world: &mut ServerWorld, place: (SiteId, u32), id: Id) -> Option<&mut Mob> {
    let population = world.populations.0.get_mut(&place)?;
    population.mobs.iter_mut().find(|one| one.id == id)
}
