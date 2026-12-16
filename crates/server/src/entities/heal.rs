//! Mobs as a spell's caster sees them, and healed by one.

use shared::combat::Body;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::protocol::CharacterId;
use shared::sheet::Feeling;
use shared::spell::Side;
use shared::vitals::{Points, Vital};

use crate::ServerWorld;
use crate::combat::health_left;
use crate::storage::SiteId;

/// A mob a spell might hit: where its body is, and which side it is on as
/// the caster sees it (`Viewer`).
pub(crate) struct SpellMob {
    pub id: Id,
    pub body: Body,
    pub side: Side,
    /// What it resists harmful magic with (`spell::resistance`): its Aura,
    /// with no skills, more under a Warding spell.
    pub resistance: u64,
    /// What it resists paralysis and illusions with (`spell::will`).
    pub will: u64,
}

/// Who casts, for which side each mob is on.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Viewer {
    /// A player of this kind with this entity id: a mob unfriendly to them
    /// (`Mob::feeling_shown`) is an enemy, any other neutral.
    Player(CreatureKind, Id),
    /// A mob, itself the caster (`mob_caster::side_to`).
    Mob(Id),
}

/// Every mob on this site level (`Visit::population`) as `viewer` casting a
/// spell sees them.
pub(crate) fn mobs_for_spell(
    world: &ServerWorld,
    place: (SiteId, u32),
    viewer: Viewer,
) -> Vec<SpellMob> {
    let Some(population) = world.populations.0.get(&place) else {
        return Vec::new();
    };
    let caster = match viewer {
        Viewer::Mob(id) => population.mobs.iter().find(|one| one.id == id),
        Viewer::Player(..) => None,
    };
    let relief = population.relief();
    (population.mobs.iter())
        .map(|one| SpellMob {
            id: one.id,
            body: Body::on(relief, one.spot, one.size()),
            side: match (viewer, caster) {
                // A companion is a friend to its owner and their group.
                (Viewer::Player(_, id), _) if one.sides_with(id) => Side::Friend,
                (Viewer::Player(kind, id), _) => {
                    match one.feeling_shown(kind, Some(&CharacterId(id))) {
                        Feeling::Unfriendly => Side::Enemy,
                        _ => Side::Neutral,
                    }
                }
                (Viewer::Mob(_), Some(caster)) => super::mob_caster::side_to(world, caster, one),
                (Viewer::Mob(_), None) => Side::Neutral,
            },
            resistance: shared::spell::resistance(&one.attributes, None) * one.spells.resisting()
                / 1000,
            will: shared::spell::will(&one.attributes, None) * one.spells.resisting() / 1000,
        })
        .collect()
}

/// A mob on this site level is given this much Health, never past its most:
/// how much it has now, per mille, and whether it gained any. `None` if it is
/// no longer there. It doesn't turn on the healer, whoever it is fighting:
/// taming is to build on this.
pub(crate) fn heal_mob(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    amount: Points,
    tick: u64,
) -> Option<(u16, bool)> {
    let population = world.populations.0.get_mut(&place)?;
    let one = population.mobs.iter_mut().find(|one| one.id == mob)?;
    let limits = one.limits();
    let before = one.vitals.at(Vital::Health, limits, tick);
    one.vitals.restore(Vital::Health, amount, limits, tick);
    // Healing stanches a bleeding wound (combat feedback plan PR 5).
    one.spells.bleed = None;
    let gained = one.vitals.at(Vital::Health, limits, tick) > before;
    Some((health_left(&one.vitals, limits, tick), gained))
}
