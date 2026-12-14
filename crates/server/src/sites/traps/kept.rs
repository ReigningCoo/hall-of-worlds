//! Where traps are kept (traps plan PR 4): in their site level's save
//! (`LevelSave::traps`), by the site's own cells. A cutout's in the
//! wilderness is its site's first level's (`Mirror`), so a player there meets
//! the same traps as one in the site. The wilderness's own cells keep theirs
//! (snares and jaw traps set to hunt, PR 10) on its one level, by the
//! visit's cells as its bodies are.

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
    /// keeps its traps: a cutout's site in the wilderness (none in a cutout
    /// with no site), else the visit's own level.
    pub(crate) fn trap_cell(&self, (x, y): (i64, i64)) -> Option<(TrapPlace, (i32, i32))> {
        let mirrored = (self.mirrors.iter()).find_map(|m| m.of(x, y).map(|at| (m.id, m.index, at)));
        let (site, index, (x, y)) = match mirrored {
            Some(mirrored) if self.is_wilderness() => mirrored,
            _ if self.is_wilderness() && self.shares(x, y) => return None,
            _ => (self.id, self.index, (x, y)),
        };
        let cell = (i32::try_from(x).ok()?, i32::try_from(y).ok()?);
        Some((TrapPlace { site, index }, cell))
    }

    /// Where the player stands, as a trap's level and cell.
    pub(crate) fn trap_here(&self) -> Option<(TrapPlace, (i32, i32))> {
        self.trap_cell(self.position())
    }

    /// The levels whose traps can be met on this visit: its own, and in the
    /// wilderness its cutouts' sites'.
    pub(crate) fn trap_places(&self) -> Vec<TrapPlace> {
        let own = TrapPlace {
            site: self.id,
            index: self.index,
        };
        let mirrored = (self.mirrors.iter()).map(|m| TrapPlace {
            site: m.id,
            index: m.index,
        });
        match self.is_wilderness() {
            true => mirrored.chain([own]).collect(),
            false => vec![own],
        }
    }

    /// This visit's cell for a trap's cell `(x, y)` on `place`, if it is on it:
    /// `trap_cell` the other way.
    pub(crate) fn visit_cell(&self, place: TrapPlace, (x, y): (i32, i32)) -> Option<(i64, i64)> {
        let (x, y) = (i64::from(x), i64::from(y));
        let own = place.site == self.id && place.index == self.index;
        if !self.is_wilderness() || own {
            let kept = self.trap_cell((x, y)).is_some_and(|(p, _)| p == place);
            return (own && kept).then_some((x, y));
        }
        (self.mirrors.iter())
            .filter(|m| m.id == place.site && m.index == place.index)
            .map(|m| (x - m.offset.0, y - m.offset.1))
            .find(|&(vx, vy)| self.trap_cell((vx, vy)).is_some_and(|(p, _)| p == place))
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
