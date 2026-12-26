//! What a companion looks like, for its picture in the client's panels:
//! its body as rolled (or its own looks, tamed) and what it wears.

use shared::mob::EntityLook;
use shared::sheet::Feeling;

use crate::ServerWorld;
use crate::storage::CompanionSave;

/// A companion's look, as its owner is told it (Friendly, at no place).
pub(super) fn look_of(world: &ServerWorld, save: &CompanionSave) -> EntityLook {
    let spawn = crate::entities::companion::spawn_as(save.seed, save.creature, save.gender, (0, 0));
    EntityLook {
        id: save.companion.id,
        kind: save.creature,
        gender: save.gender,
        name: Some(save.companion.name.clone()),
        appearance: (save.looks.clone()).unwrap_or_else(|| spawn.appearance.clone()),
        feeling: Feeling::Friendly,
        x: 0,
        y: 0,
        worn: crate::entities::escortee_worn(world, &spawn),
        mark: None,
        heading: shared::facing::Heading(0),
        boss: None,
        rank: None,
        void: false,
        stage: shared::livestock::Stage::Adult,
        light: 0,
        never_trades: false,
        sneaking: false,
        title: None,
        size: None,
        flight: None,
        asleep: false,
        gripping: false,
        companion: None,
        health: shared::mob::HealthSeen::FULL,
    }
}
