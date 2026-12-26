//! Puzzle parts in play (trap puzzles plan PR 3): each part is kept on its
//! puzzle trap (`SetTrap::puzzle`), so in its trap's level's save, though
//! it may stand on another floor of the site; its state is shared by
//! everyone, as doors are. A player beside one flips it (`TrapAsk::Work`
//! with `ByHand::Flip`), the trap safe while every part is right
//! (`SetTrap::flip`); a trapped puzzle's part moved away from its wanted
//! state sets the trap off on its own cell, as if stepped into. Mobs never
//! flip parts.

use shared::id::Id;
use shared::trap::{PuzzlePart, SetTrap};

use super::{TrapNow, TrapPlace, Victim, set_off, trap_mut};
use crate::ServerWorld;
use crate::connections::Client;

/// A puzzle's part on a level: its trap (where that is kept), its number
/// and it.
#[derive(Clone, Debug)]
pub(crate) struct PartHere {
    pub(crate) place: TrapPlace,
    pub(crate) trap: SetTrap,
    pub(crate) index: usize,
    pub(crate) part: PuzzlePart,
}

impl PartHere {
    /// Its trap's id.
    pub(crate) fn trap_id(&self) -> Id {
        self.trap.id
    }
}

/// Every puzzle part standing on `place`, whichever floor of the site its
/// trap is on.
pub(crate) fn parts_on(world: &mut ServerWorld, place: TrapPlace) -> Vec<PartHere> {
    let mut found = Vec::new();
    for (&index, level) in &world.site(place.site).levels {
        for trap in level.traps.iter().flatten() {
            let Some(puzzle) = &trap.puzzle else { continue };
            for (number, part) in puzzle.parts.iter().enumerate() {
                if part.at.level == place.index {
                    found.push(PartHere {
                        place: TrapPlace {
                            site: place.site,
                            index,
                        },
                        trap: trap.clone(),
                        index: number,
                        part: *part,
                    });
                }
            }
        }
    }
    found
}

/// Flips every part at `cell` of `place` (stood at or set in its wall);
/// a trapped wrong flip sets its trap off. Whether any was flipped, and
/// whether a puzzle was solved by it for the first time.
pub(crate) fn flip_at(
    world: &mut ServerWorld,
    clients: &mut [Client],
    (place, cell): (TrapPlace, (i32, i32)),
    now: TrapNow,
) -> (bool, bool) {
    let here: Vec<PartHere> = (parts_on(world, place).into_iter())
        .filter(|p| p.part.at.cell == cell || p.part.at.wall == Some(cell))
        .collect();
    let (mut flipped, mut first) = (false, false);
    for part in here {
        let Some(trap) = trap_mut(world, part.place, part.trap_id()) else {
            continue;
        };
        let Ok(flip) = trap.flip(part.index) else {
            continue;
        };
        let after = trap.clone();
        flipped = true;
        first |= flip.first;
        bevy::log::debug!("Puzzle part flipped: {flip:?}");
        if flip.set_off && super::is_ready(world, &after, now) {
            set_off(world, clients, (part.place, after.id), Victim::Nobody, now);
        }
    }
    (flipped, first)
}
