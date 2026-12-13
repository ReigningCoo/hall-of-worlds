//! `DrinkMemory`: what a mob knows of its own potions and drinking, kept on
//! its `Fight` and never saved, so a mob unloaded may drink again at once.

use shared::brewing::Cooldowns;
use shared::id::Id;
use shared::item::Inventory;

use super::carried::{MobPotion, potions_of};

/// The potions it carries (`Mob::regear` works them out again), the
/// cooldowns of what it drank lately, when it next thinks of drinking, and
/// the stacks drunk from this tick, to be emptied in its gear
/// (`make_drinks`).
#[derive(Clone, Debug, Default)]
pub(crate) struct DrinkMemory {
    pub(crate) potions: Vec<MobPotion>,
    pub(crate) cooldowns: Cooldowns,
    pub(crate) next_think: u64,
    pub(crate) drunk: Vec<Id>,
}

impl DrinkMemory {
    /// Knowing only the potions in `carrying`.
    pub(crate) fn carrying(carrying: &Inventory) -> Self {
        Self {
            potions: potions_of(carrying),
            ..Self::default()
        }
    }
}
