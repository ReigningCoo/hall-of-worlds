//! Characters' own traps (traps plan PR 6): each kept on its level with when
//! it goes (`SetTrap::expires`), and listed on its setter's save
//! (`CharacterWorldSave::own_traps`) to count them against
//! `trap::MOST_OWN_TRAPS`. A trap past its time is taken off its level when
//! a player is on that level (`known_tell.rs`) and when its setter sets
//! another; one gone otherwise (disarmed, say) leaves their list then too.

use shared::id::Id;

use super::{TrapPlace, traps_on};
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::OwnTrap;

/// Takes the traps on `place` past their time by `now` (real seconds) off
/// it.
pub(crate) fn expire_traps(world: &mut ServerWorld, place: TrapPlace, now: u64) {
    if !traps_on(world, place).iter().any(|t| t.is_expired(now)) {
        return;
    }
    remove_traps(world, place, |trap| trap.is_expired(now));
}

/// Takes trap `id` off `place`. Whether it was there.
pub(crate) fn remove_trap(world: &mut ServerWorld, place: TrapPlace, id: Id) -> bool {
    if !traps_on(world, place).iter().any(|t| t.id == id) {
        return false;
    }
    remove_traps(world, place, |trap| trap.id == id);
    true
}

fn remove_traps(
    world: &mut ServerWorld,
    place: TrapPlace,
    gone: impl Fn(&shared::trap::SetTrap) -> bool,
) {
    let saved = world.site_mut(place.site).levels.get_mut(&place.index);
    if let Some(traps) = saved.and_then(|level| level.traps.as_mut()) {
        let taken: Vec<Id> = (traps.iter())
            .filter(|trap| gone(trap))
            .map(|trap| trap.id)
            .collect();
        traps.retain(|trap| !taken.contains(&trap.id));
        // Nothing still leads on to them: a link kept would use up one of
        // the few a sequence may have.
        for trap in traps {
            trap.links.next.retain(|next| !taken.contains(next));
        }
    }
}

impl Client {
    /// How many traps they have set now (real seconds `now`): those past
    /// their time are taken off their levels, and those gone from them off
    /// their list.
    pub(crate) fn own_traps_now(&mut self, world: &mut ServerWorld, now: u64) -> usize {
        let before = self.character.own_traps.len();
        let mut kept = Vec::new();
        for own in std::mem::take(&mut self.character.own_traps) {
            let place = TrapPlace {
                site: own.site,
                index: own.index,
            };
            if own.expires <= now {
                remove_trap(world, place, own.id);
            } else if traps_on(world, place).iter().any(|t| t.id == own.id) {
                kept.push(own);
            }
        }
        self.unsaved |= kept.len() != before;
        self.character.own_traps = kept;
        self.character.own_traps.len()
    }

    /// Lists trap `id` they have just set on `place`, going at `expires`.
    pub(crate) fn keep_own_trap(&mut self, place: TrapPlace, id: Id, expires: u64) {
        self.character.own_traps.push(OwnTrap {
            site: place.site,
            index: place.index,
            id,
            expires,
        });
        self.unsaved = true;
    }
}
