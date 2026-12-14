//! Generated sequences: some ground and wall traps set off one or two others
//! nearby, and some are begun by a tripwire or pressure plate a few cells
//! off (a tripwire opening a pit behind the player). Within the links' own
//! limits (`Links::may_add`). Shares are first guesses.

use super::{Denizen, TrapGround, spots};
use crate::id::Id;
use crate::trap::{
    LINK_CELLS, Links, MOST_IN_SEQUENCE, SetTrap, Setter, TrapAt, TrapPiece, TriggerItem, sequence,
};

/// Out of 100: how many ground and wall traps link on to others.
pub(super) const LINK_PERCENT: u64 = 25;
/// The most a generated trap links to.
const MOST_LINKED: usize = 2;
/// Out of 100: how many ground traps are begun by a trigger item.
pub(super) const TRIGGER_PERCENT: u64 = 15;
/// How far a trigger item is from the trap it begins.
const TRIGGER_CELLS: i64 = 3;

fn on_ground(trap: &SetTrap) -> bool {
    matches!(trap.at, TrapAt::Cell { .. } | TrapAt::Wall { .. })
}

fn cell_of(trap: &SetTrap) -> (i32, i32) {
    trap.at.cell()
}

/// The steps of the sequence `start` begins among `traps`.
fn steps(traps: &[SetTrap], start: Id) -> Vec<Vec<Id>> {
    sequence(start, |id| {
        traps.iter().find(|t| t.id == id).map(|t| &t.links)
    })
}

/// Links some ground and wall traps on to others near them that nothing
/// links to yet.
pub(super) fn link(traps: &mut [SetTrap], roll: &impl Fn(&[i64]) -> u64) {
    for from in 0..traps.len() {
        let (x, y) = cell_of(&traps[from]);
        let (x, y) = (i64::from(x), i64::from(y));
        if !on_ground(&traps[from]) || roll(&[x, y, 30]) % 100 >= LINK_PERCENT {
            continue;
        }
        for to in 0..traps.len() {
            if traps[from].links.next.len() >= MOST_LINKED {
                break;
            }
            let to_id = traps[to].id;
            let linked_to = traps.iter().any(|t| t.links.next.contains(&to_id));
            if to == from || !on_ground(&traps[to]) || linked_to {
                continue;
            }
            let now = steps(traps, traps[from].id);
            let theirs = steps(traps, to_id);
            if theirs.iter().flatten().any(|&id| id == traps[from].id) {
                continue;
            }
            let len = theirs.iter().map(Vec::len).sum();
            let (a, b) = (cell_of(&traps[from]), cell_of(&traps[to]));
            if traps[from].links.may_add(a, b, to_id, &now, len).is_ok() {
                traps[from].links.next.push(to_id);
            }
        }
    }
}

/// Puts a tripwire or pressure plate before some ground traps, linked to
/// them, as the first of their sequence.
pub(super) fn add_triggers(
    traps: &mut Vec<SetTrap>,
    ground: &TrapGround,
    denizens: &[Denizen],
    roll: &impl Fn(&[i64]) -> u64,
    new_id: &mut impl FnMut() -> Id,
) {
    let mut added: Vec<(usize, SetTrap)> = Vec::new();
    for (index, trap) in traps.iter().enumerate() {
        let TrapAt::Cell { x, y } = trap.at else {
            continue;
        };
        let (x, y) = (i64::from(x), i64::from(y));
        let pick = roll(&[x, y, 31]);
        let len: usize = steps(traps, trap.id).iter().map(Vec::len).sum();
        if pick % 100 >= TRIGGER_PERCENT || len >= MOST_IN_SEQUENCE {
            continue;
        }
        let taken = |at: (i64, i64)| {
            let others = traps.iter().chain(added.iter().map(|(_, t)| t));
            others
                .map(cell_of)
                .any(|c| (i64::from(c.0), i64::from(c.1)) == at)
        };
        let reach = TRIGGER_CELLS.min(i64::from(LINK_CELLS));
        let mut spots: Vec<(i64, i64)> = (-reach..=reach)
            .flat_map(|dy| (-reach..=reach).map(move |dx| (x + dx, y + dy)))
            .filter(|&at| at != (x, y) && spots::fits(ground, denizens, at) && !taken(at))
            .collect();
        if spots.is_empty() {
            continue;
        }
        spots.sort_unstable();
        let (tx, ty) = spots[((pick / 100) % spots.len() as u64) as usize];
        let item = match (pick / 10_000) % 5 {
            0 | 1 => TriggerItem::PressurePlate,
            _ => TriggerItem::Tripwire,
        };
        let at = TrapAt::Cell {
            x: tx as i32,
            y: ty as i32,
        };
        let piece = TrapPiece::Trigger(item);
        let mut trigger = SetTrap::new(new_id(), piece, at, trap.quality, Setter::Site);
        trigger.links = Links {
            next: vec![trap.id],
        };
        added.push((index, trigger));
    }
    // Each trigger just before its trap, from the last so the places hold.
    for (index, trigger) in added.into_iter().rev() {
        traps.insert(index, trigger);
    }
}
