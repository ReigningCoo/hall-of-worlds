//! What the wilderness's own mobs were made with. It is rolled again each time
//! a block's mobs are made, so it is saved only once something of the mob's is
//! (`gear::record_of`: it is hurt, uses up a potion, draws its sidearm, is
//! given something) and until then kept with the area, to fall when it dies.

use shared::body::has_hands;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::Inventory;

use super::WildAreas;

impl WildAreas {
    /// `id`, a `kind`, has been made with `gear`: kept if it has any, or
    /// could take some up.
    pub(super) fn keep_gear(&mut self, id: Id, kind: CreatureKind, gear: &Inventory) {
        if !gear.items.is_empty() || has_hands(kind) {
            self.gear.insert(id, gear.clone());
        }
    }

    /// What `id` was made with, no longer kept here.
    pub(in crate::entities) fn take_gear(&mut self, id: Id) -> Option<Inventory> {
        self.gear.remove(&id)
    }

    /// What `id` was made with, if nothing of it is saved yet.
    pub(in crate::entities) fn gear_of(&self, id: Id) -> Option<&Inventory> {
        self.gear.get(&id)
    }
}
