//! Companions an area of the wilderness lets go of, with the block they stood
//! in or as it closes: held, as they are, for the rest of the tick, until
//! `companions::keep` puts each back with its owner.

use shared::id::Id;

use super::super::Mob;
use super::WildAreas;

impl WildAreas {
    /// These companions' area has let go of them.
    pub(super) fn part(&mut self, companions: Vec<Mob>) {
        self.parted.extend(companions);
    }

    /// Takes up companion `id`, if its area let go of it this tick.
    pub(in crate::entities) fn take_parted(&mut self, id: Id) -> Option<Mob> {
        let index = self.parted.iter().position(|mob| mob.id == id)?;
        Some(self.parted.swap_remove(index))
    }

    /// Lets go for good of those nobody took up: their owners have left.
    pub(crate) fn forget_parted(&mut self) {
        self.parted.clear();
    }
}

#[cfg(test)]
mod tests;
