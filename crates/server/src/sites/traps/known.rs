//! What each character knows of traps (traps plan PR 5): kept on their save
//! per site level by trap id (`CharacterWorldSave::traps`), found (of
//! unknown kind) or identified. A trap not hidden (caltrops, a sprung pit)
//! and a trap of their own are known to them anyway. Whatever they learn is
//! also given to their group mates (`connections::group::Found`).

use shared::id::Id;
use shared::trap::{SetTrap, Setter};

use super::TrapPlace;
use crate::connections::Client;
use crate::connections::group::Found;
use crate::storage::RememberedTrap;

impl Client {
    /// What they remember of trap `id` on `place`.
    pub(crate) fn remembered_trap(&self, place: TrapPlace, id: Id) -> Option<RememberedTrap> {
        let level = self.character.traps.get(&place.site)?.get(&place.index)?;
        level.get(&id).copied()
    }

    /// Whether they know `trap` on `place` is there: remembered, not hidden,
    /// or theirs.
    pub(crate) fn knows_trap(&self, place: TrapPlace, trap: &SetTrap) -> bool {
        !trap.hidden
            || trap.setter == Setter::Character(self.entity_id())
            || self.remembered_trap(place, trap.id).is_some()
    }

    /// They learn of `trap` on `place`, identified (its kind known) or only
    /// found; their group mates learn it too. Whether it was news to them.
    pub(crate) fn learn_trap(
        &mut self,
        place: TrapPlace,
        trap: &SetTrap,
        identified: bool,
    ) -> bool {
        let known = RememberedTrap {
            at: trap.at,
            piece: identified.then_some(trap.piece),
        };
        let news = self.remember_trap(place, trap.id, known);
        if news {
            self.found(Found::Trap {
                place,
                id: trap.id,
                known,
            });
        }
        news
    }

    /// Remembers trap `id` on `place` as `known`, never forgetting a kind
    /// already identified. Whether that changed what they knew.
    pub(crate) fn remember_trap(
        &mut self,
        place: TrapPlace,
        id: Id,
        known: RememberedTrap,
    ) -> bool {
        let site = self.character.traps.entry(place.site).or_default();
        let level = site.entry(place.index).or_default();
        let before = level.get(&id).copied();
        let piece = before.and_then(|before| before.piece).or(known.piece);
        let after = RememberedTrap { piece, ..known };
        if before == Some(after) {
            return false;
        }
        level.insert(id, after);
        self.unsaved = true;
        true
    }

    /// Forgets trap `id` on `place` (it has gone). Whether they knew it.
    pub(crate) fn forget_trap(&mut self, place: TrapPlace, id: Id) -> bool {
        let Some(level) =
            (self.character.traps.get_mut(&place.site)).and_then(|site| site.get_mut(&place.index))
        else {
            return false;
        };
        let known = level.remove(&id).is_some();
        if level.is_empty()
            && let Some(site) = self.character.traps.get_mut(&place.site)
        {
            site.remove(&place.index);
            if site.is_empty() {
                self.character.traps.remove(&place.site);
            }
        }
        self.unsaved |= known;
        known
    }
}
