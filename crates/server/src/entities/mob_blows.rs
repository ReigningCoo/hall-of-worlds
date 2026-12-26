//! A mob's blow landing on another mob (mob behaviour plan PR 4): by the same
//! combat rules as on a player (`Fighter::harm`), then harmed as by a player
//! (`harm_mob`): it remembers the attacker by its id, turns on it or flees,
//! its band and allies who see it join in, and it may die. A blow off the
//! attacker's natural zone leaves it out of position (`OutOfPosition`). A
//! critical by `Fight::critical`. A venomous bite or sting poisons it
//! (`wound_mob`); a constrictor's coils hold it (`coil_mob`).

use shared::coating::enters;
use shared::combat::{Fighter, Natural, PRACTICE_PER_BLOW, Placed, critical_harm};
use shared::creature::{CreatureKind, coiled};
use shared::id::Id;

use super::fight::MobBlow;
use super::harmed::{Harmer, harm_mob};
use crate::ServerWorld;
use crate::combat::luck;
use crate::storage::SiteId;

/// Lands `blow`, struck on `place` this tick, if it is a blow landing and both
/// mobs are still there.
pub(super) fn strike_mob(world: &mut ServerWorld, place: (SiteId, u32), blow: MobBlow, tick: u64) {
    let MobBlow::Landed {
        mob,
        target,
        kind,
        attributes,
        wielded,
        guard,
        skills,
        swing,
        body,
    } = blow
    else {
        return;
    };
    let Some(population) = world.populations.0.get(&place) else {
        return;
    };
    let find = |id| population.mobs.iter().find(|one| one.id == id);
    let (Some(attacker), Some(defender)) = (find(mob), find(target)) else {
        return;
    };
    let mut fighter = Fighter::mob(kind, &attributes, *wielded, &[], guard);
    fighter.skills = skills.as_deref();
    let placed = Placed {
        attacker: body,
        target: defender.body(population.relief()),
        heading: defender.heading,
    };
    let mut rng = luck(tick, mob, target);
    let hit = fighter.harm(&swing, &defender.defender(tick), Some(&placed), &mut rng);
    let mut by = Harmer {
        id: mob,
        position: attacker.position,
        kind,
        member: Some(attacker.member()),
        struck: hit.struck,
        critical: false,
        how: shared::combat::HarmKind::Blow,
    };
    // A blow on one caught off guard is a critical, as is a hidden part met
    // for the first time this fight, or one rolled by skill.
    let off_guard = defender.off_guard();
    // A hireling practises its weapon, or its defence, as a player would
    // (companions' home plan PR 4).
    let defending = defender.fighter().practised_defending(hit.shield);
    let blow = (PRACTICE_PER_BLOW, tick);
    world.practise_mob((place, mob), fighter.practised_by(&swing), blow);
    world.practise_mob((place, target), defending, blow);
    let Some(defender) = (world.populations.0.get_mut(&place))
        .and_then(|population| population.mobs.iter_mut().find(|one| one.id == target))
    else {
        return;
    };
    let critical = (defender.fight).critical(mob, (off_guard, hit.hidden, hit.skilled), tick);
    let harm = critical_harm(hit.harm, critical);
    by.critical = critical.is_some();
    mob_out_of_position(world, place, mob, hit.natural, tick);
    // The wilderness's live areas are all on its one level.
    let here_index = match place.0 {
        SiteId::Wilderness => 0,
        _ => place.1,
    };
    let landed = harm_mob(world, (place, here_index), target, harm, by, tick);
    // A constrictor's coils hold one left alive (Bestiary plan PR 13).
    let alive = landed.as_ref().is_some_and(|landed| landed.left > 0);
    if let Some(natural) = swing
        .weapon
        .natural
        .filter(|_| alive && hit.struck.is_some())
    {
        let coils = (kind, attributes.strength, natural);
        if let Some(until) = coil_mob(world, place, target, coils, tick) {
            super::grip::mob_grips(world, place, mob, (target, until));
        }
    }
    // A venomous bite or sting gets in as a coating's poison does (Bestiary
    // plan PR 10).
    let venom = swing.weapon.natural.and_then(|natural| natural.venom(kind));
    if let (Some(venom), Some(landed)) = (venom, landed)
        && landed.left > 0
        && enters(hit.struck.map(|struck| struck.damage), landed.harm)
    {
        let poisoned = Harmer {
            how: shared::combat::HarmKind::Poison,
            ..by
        };
        super::wound_mob(world, place, target, &venom, poisoned, tick);
    }
    // A critical cut or stab may leave it bleeding (combat feedback plan PR 5).
    let bleed = shared::combat::Bleed::of(by.critical, hit.struck, harm, hit.skill, tick);
    super::bleed_mob(world, place, target, bleed, by);
}

/// Wraps mob `target` on `place` in the coils of a mob of `kind` and
/// `strength` that struck it with `natural`, unless it is entangled already: until when.
fn coil_mob(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    target: Id,
    (kind, strength, natural): (CreatureKind, u16, Natural),
    tick: u64,
) -> Option<u64> {
    if !kind.constricts(natural) || super::entangled_mob(world, place, target) {
        return None;
    }
    let (_, held, size) = super::held_mob(world, place, target)?;
    let snake = kind.def().size;
    let effect = coiled(kind, natural, snake, strength, size, held, tick)?;
    let until = effect.end;
    super::entangle_mob(world, place, target, vec![effect], tick).then_some(until)?
}

/// Moves the blows struck on `place` this tick (`blows` from `first`) at
/// mobs among `creatures` into `on_mobs`, to land once every level has had
/// its turn; those at players stay.
pub(super) fn sort_blows(
    place: (SiteId, u32),
    creatures: &[super::Spot],
    (blows, first): (&mut Vec<MobBlow>, usize),
    on_mobs: &mut Vec<((SiteId, u32), MobBlow)>,
) {
    let made: Vec<MobBlow> = blows.drain(first..).collect();
    for blow in made {
        let at = |one: &super::Spot| one.id == blow.target() && one.member.is_some();
        match creatures.iter().any(at) {
            true => on_mobs.push((place, blow)),
            false => blows.push(blow),
        }
    }
}

/// Leaves mob `id` on `place` out of position if its blow landed off its
/// natural zone (`OutOfPosition::after`).
pub(crate) fn mob_out_of_position(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    id: shared::id::Id,
    natural: bool,
    tick: u64,
) {
    let population = world.populations.0.get_mut(&place);
    let mob = population.and_then(|p| p.mobs.iter_mut().find(|one| one.id == id));
    if let Some(mob) = mob {
        mob.fight.out_of_position.after(natural, tick);
    }
}
