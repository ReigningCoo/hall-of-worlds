//! A pet for sale's picture (companions plan PR 7, `shared::pet`): the
//! animal itself, grown, rolled from its seed as the companion it becomes
//! will be (`shared::mob::spawn_at`, as the server's `companions/give.rs`).

use shared::livestock::Stage;
use shared::pet::PetForm;

use super::Look;

/// How a pet for sale looks: its body.
pub(super) fn pet_look(pet: &PetForm) -> Option<Look> {
    let spawn = shared::mob::spawn_at(pet.seed, pet.creature, 0, (0, 0));
    super::character::character_look_at(
        pet.creature,
        spawn.gender,
        Stage::Adult,
        &spawn.appearance,
        &[],
    )
}
