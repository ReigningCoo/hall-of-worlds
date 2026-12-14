//! Where traps are kept (traps plan PR 4): in their site level's save
//! (`LevelSave::traps`), by the site's own cells. A cutout's in the
//! wilderness is its site's first level's (`Mirror`), so a player there meets
//! the same traps as one in the site.

use shared::id::Id;
use shared::trap::SetTrap;

use crate::ServerWorld;
use crate::sites::Visit;
use crate::storage::SiteId;

/// A site level traps are kept on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct TrapPlace {
    pub(crate) site: SiteId,
    pub(crate) index: u32,
}

impl Visit {
    /// The level and its own cell where cell `(x, y)` of this visit's level
    /// keeps its traps: a cutout's site in the wilderness (none elsewhere
    /// there), else the visit's own level.
    pub(crate) fn trap_cell(&self, (x, y): (i64, i64)) -> Option<(TrapPlace, (i32, i32))> {
        let (site, index, (x, y)) = match self.is_wilderness() {
            true => (self.mirrors.iter()).find_map(|m| m.of(x, y).map(|at| (m.id, m.index, at)))?,
            false => (self.id, self.index, (x, y)),
        };
        let cell = (i32::try_from(x).ok()?, i32::try_from(y).ok()?);
        Some((TrapPlace { site, index }, cell))
    }

    /// Where the player stands, as a trap's level and cell.
    pub(crate) fn trap_here(&self) -> Option<(TrapPlace, (i32, i32))> {
        self.trap_cell(self.position())
    }
}

/// The traps kept on `place` (none placed yet reads as none).
pub(crate) fn traps_on(world: &mut ServerWorld, place: TrapPlace) -> &[SetTrap] {
    let saved = world.site(place.site).levels.get(&place.index);
    saved
        .and_then(|level| level.traps.as_deref())
        .unwrap_or(&[])
}

/// Trap `id` on `place`, to change (its site saved).
pub(crate) fn trap_mut(world: &mut ServerWorld, place: TrapPlace, id: Id) -> Option<&mut SetTrap> {
    let saved = world.site_mut(place.site).levels.get_mut(&place.index)?;
    saved.traps.as_mut()?.iter_mut().find(|trap| trap.id == id)
}
