//! Mobs and traps (traps plan PR 4): where each of a site level's mobs
//! stands and what it weighs, for setting traps off (`sites::traps`), and a
//! trap's hit laid on one: its harm as from the trap (or whoever set it),
//! bleeding, slowing and holds as entangling, a coating's poison and a gas
//! trap's spores as a spell's lasting poison. Mobs' mouths are never
//! covered against spores yet.

use shared::bonus::Source;
use shared::id::Id;

use super::super::harmed::{Harmer, harm_mob};
use super::super::spells::{find, lay_on_mob};
use super::super::{bleed_mob, entangle_mob};
use crate::ServerWorld;
use crate::sites::traps::{TrapBody, TrapHit};
use crate::storage::SiteId;

/// One of a level's mobs, as traps see it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TrapMob {
    pub(crate) id: Id,
    pub(crate) kind: shared::creature::CreatureKind,
    pub(crate) cell: (i64, i64),
    pub(crate) grams: u32,
    pub(crate) levitating: bool,
    /// One of the level's own (not an escort or The Way Inn's folk), which
    /// knows its traps (`sites::traps`' `denizens.rs`).
    pub(crate) denizen: bool,
    /// Whose companion it is, which knows the traps they do.
    pub(crate) owner: Option<Id>,
}

/// Every mob of the population on `place`, as traps see it.
pub(crate) fn mobs_for_traps(world: &ServerWorld, place: (SiteId, u32)) -> Vec<TrapMob> {
    let Some(population) = world.populations.0.get(&place) else {
        return Vec::new();
    };
    (population.mobs.iter())
        .map(|one| TrapMob {
            id: one.id,
            kind: one.kind,
            cell: one.position,
            grams: one.kind.def().weight,
            levitating: one.levitating(),
            denizen: one.is_denizen(),
            owner: one.companion().map(|tie| tie.owner),
        })
        .collect()
}

/// What mob `mob` on `place` brings against a trap, if it is there.
pub(crate) fn trap_mob_body(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
) -> Option<TrapBody> {
    let one = find(world, place, mob)?;
    let attributes = *one.spells.attributes().unwrap_or(&one.attributes);
    Some(TrapBody {
        id: one.id,
        attributes,
        dodging: 0,
        observation: 0,
        worn: one.worn.clone(),
        climbing: 0,
        guarded: shared::fungus::Guarded {
            hands: false,
            mouth: false,
        },
        eater: shared::fungus::Eater {
            most_health: one.limits().health,
            easy: false,
        },
    })
}

/// `hit` lies on mob `mob` on `place` (its level `index`), as from `by`:
/// whether it is still there.
pub(crate) fn trap_mob(
    world: &mut ServerWorld,
    (place, index): ((SiteId, u32), u32),
    mob: Id,
    hit: &TrapHit,
    by: Harmer,
    tick: u64,
) -> bool {
    let tangling = |source| matches!(source, Source::Entangled(_));
    let (tangles, others): (Vec<_>, Vec<_>) =
        (hit.effects.iter().cloned().chain(hit.hold.clone())).partition(|e| tangling(e.source));
    if !tangles.is_empty() && !entangle_mob(world, place, mob, tangles, tick) {
        return false;
    }
    let spores = hit
        .spores
        .iter()
        .flat_map(|(_, effects)| effects.iter().cloned());
    for effect in others.into_iter().chain(spores) {
        lay_on_mob(world, place, mob, effect, (by.poisoning(), index), tick);
    }
    bleed_mob(world, (place, index), mob, hit.bleed, by);
    if hit.harm > shared::vitals::Points::ZERO {
        let by = Harmer {
            struck: hit.struck,
            ..by
        };
        harm_mob(world, (place, index), mob, hit.harm, by, tick);
    }
    find(world, place, mob).is_some()
}
