//! A craft's trap pieces for its draft writer's `only` (traps plan PR 10):
//! Smithing's Patterns offer its devices, Woodwork's Plans the deadfall and
//! pressure plate, Leatherwork's Templates snares and tripwires.

use shared::trap::{TrapCraft, pieces_made_by};

use super::OptionValue;

/// The trap pieces `craft` makes, as the writer's choices.
pub fn trap_only(craft: TrapCraft) -> Vec<OptionValue> {
    (pieces_made_by(craft).into_iter())
        .map(OptionValue::Trap)
        .collect()
}
