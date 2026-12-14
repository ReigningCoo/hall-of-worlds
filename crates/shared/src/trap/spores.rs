//! A gas trap's cloud (traps plan PR 8): the spores of a fungus whose poison
//! is breathed in (puffballs, the cellar cup, split gill: `fungus::handling`),
//! chosen by the trap, laid on whoever breathes it with the mouth uncovered.

use super::SetTrap;
use crate::bonus::Effect;
use crate::fungus::{Eater, Fungi, FungusDef, Guarded, Trigger, handling};

/// The fungus whose spores `trap` holds: one of the built-in fungi whose
/// poison is breathed, by the trap's id.
pub fn spores_of(trap: &SetTrap) -> Option<&'static FungusDef> {
    let breathed: Vec<&'static FungusDef> = (Fungi::built_in().iter())
        .filter(|def| (def.poison.as_ref()).is_some_and(|p| p.trigger == Trigger::Breathed))
        .collect();
    let (a, _) = trap.id.0.as_u64_pair();
    let count = u64::try_from(breathed.len()).ok().filter(|&n| n > 0)?;
    breathed.get(usize::try_from(a % count).ok()?).copied()
}

/// What breathing `trap`'s cloud at action tick `now` lays on someone
/// `guarded` so: nothing through a covered mouth.
pub fn breathe(
    trap: &SetTrap,
    guarded: Guarded,
    now: u64,
    eater: Eater,
) -> Option<(&'static FungusDef, Vec<Effect>)> {
    let def = spores_of(trap)?;
    let effects = handling(def, guarded, now, eater);
    (!effects.is_empty()).then_some((def, effects))
}
