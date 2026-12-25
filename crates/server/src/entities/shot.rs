//! A mob struck by a shot or throw (ranged weapons plan PR 5): harmed through
//! its armour where it lands (`Fighter::shot_harm`), doubled on one caught
//! off guard (a sneak attack), as a blow would be; and what stays in it.
//! Its held shield may stop it (shields plan PR 4), far more often when it
//! sees it coming: the shooter is whoever it is after, in its field of view.
//! A pilum stopped so lowers its Defence a while (`pierce_mob`).

use shared::combat::{Critical, Fighter, Shot, ShotHit, critical_harm, placed_block};
use shared::id::Id;
use shared::item::Item;
use shared::spot::Spot;

use super::gear::record_of;
use super::harmed::{Harmer, MobHit, harm_mob};
use crate::ServerWorld;
use crate::combat::luck;
use crate::storage::SiteId;

/// Who shot a mob, from where, and what arrived.
pub(crate) struct Shooter<'a> {
    pub id: Id,
    /// The shooter's cell, for the mob to turn to.
    pub position: (i64, i64),
    pub fighter: Fighter<'a>,
    pub shot: Shot,
    /// Where it was loosed from, for which side it lands on.
    pub from: Spot,
    /// A mob's race and band, if a mob shot it (PR 9); `None` for a player.
    pub member: Option<shared::behaviour::Member>,
}

/// What a shot did to a mob: as a blow's `MobHit`, whether armour took
/// something off it (for breaking), and whether its shield stopped it.
pub(crate) struct ShotOnMob {
    pub hit: MobHit,
    pub armour: bool,
    pub blocked: bool,
    /// By a shield standing on the ground, which no one held.
    pub placed: bool,
}

/// A shot lands on `mob` on `place` (whose own level is `here_index`): what
/// it did. `None` if it is no longer there.
pub(crate) fn shoot_mob(
    world: &mut ServerWorld,
    (place, here_index): ((SiteId, u32), u32),
    mob: Id,
    by: Shooter,
    tick: u64,
) -> Option<ShotOnMob> {
    // A shield standing on the ground in its way first (shields plan PR 8): the
    // ground is kept by the level, not by the wilderness's live area.
    let placed = crate::ground::placed_on(world, (place.0, here_index));
    let population = world.populations.0.get(&place)?;
    let one = population.mobs.iter().find(|one| one.id == mob)?;
    let mut rng = luck(tick, by.id, mob);
    let crouched = (one.kind, one.size(), one.spot);
    let behind = placed_block(&placed, crouched, by.from, &mut rng);
    let seen = one.target == Some(by.id) && one.cone().sees(by.from);
    let where_it_is = ((by.from, one.spot, one.heading), seen);
    let ShotHit {
        hit,
        armour,
        fire,
        blocked,
    } = match behind {
        Some(family) => ShotHit::stopped(family),
        None => (by.fighter).shot_harm(&by.shot, &one.defender(tick), where_it_is, &mut rng),
    };
    // A sneak attack: a shot at one caught off guard; or a critical by skill.
    let critical = Critical::of_blow(one.off_guard()).or(Critical::of_skill(hit.skilled));
    let harm = critical_harm(hit.harm, critical);
    let harm = shared::vitals::Points(harm.milli().saturating_add(fire.milli()));
    let harmer = Harmer {
        id: by.id,
        position: by.position,
        kind: by.fighter.kind,
        member: by.member,
        struck: hit.struck,
        critical: critical.is_some(),
        how: shared::combat::HarmKind::Blow,
    };
    // A critical cut or stab may leave it bleeding (combat feedback plan PR 5),
    // by the shot's own harm.
    let shot = critical_harm(hit.harm, critical);
    let bleed = shared::combat::Bleed::of(harmer.critical, hit.struck, shot, hit.skill, tick);
    let hit = harm_mob(world, (place, here_index), mob, harm, harmer, tick)?;
    super::bleed_mob(world, place, mob, bleed, harmer);
    Some(ShotOnMob {
        hit,
        armour: armour || blocked,
        blocked,
        placed: behind.is_some(),
    })
}

/// A pilum or angon stopped by mob `mob`'s shield on `place`: its Defence
/// lower a while (`ranged::pierced`), as it wrenches it out.
pub(crate) fn pierce_mob(world: &mut ServerWorld, place: (SiteId, u32), mob: Id, tick: u64) {
    if let Some(one) = super::spells::find(world, place, mob) {
        one.spells.lay(shared::ranged::pierced(tick));
        one.refresh_spells(tick);
    }
}

/// `item` (an arrow, a thrown knife) stays in `mob` on `place`, found with
/// what it carried when it dies (`gear::bury`). Given back if it isn't there.
pub(crate) fn lodge(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    item: Item,
) -> Option<Item> {
    let Some(one) = (world.populations.0.get(&place))
        .and_then(|population| population.mobs.iter().find(|one| one.id == mob))
    else {
        return Some(item);
    };
    // Nothing of a void creature is left to find it in, and a companion is
    // never found dead: it falls instead.
    if one.void || one.companion().is_some() {
        return Some(item);
    }
    let keep = (one.id, one.home_level, one.home);
    let site = one.kept_with(place.0);
    record_of(world, site, keep).carried.push(item);
    None
}
