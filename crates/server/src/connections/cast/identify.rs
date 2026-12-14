//! Identify landing on players (magic plan PR 13): what everything they wear
//! hides, whether it is magical and whether it is blessed or cursed, is found
//! out, for everyone from then on (`item::Known`); reversed (Conceal), it is
//! hidden again. Mobs show nothing of theirs yet. Cast by a player on the
//! ground (traps plan PR 10), it finds the traps kept in the cells it lands
//! on, with their kinds, as Detect Traps does short of their safeties
//! (`identify_cells`); Conceal hides none. Secret doors there are
//! `place.rs`'s.

use shared::trap::SetTrap;

use super::super::Client;
use super::caster::{Caster, Who};
use super::effects::Landing;
use crate::ServerWorld;
use crate::sites::traps::{TrapPlace, traps_on};

/// Finds out (`reveal`) or hides what the worn things of each player among
/// `targets` hide. Whether anything was found out or hidden.
pub(super) fn identify_targets(
    clients: &mut [Client],
    at: &Landing,
    targets: &[usize],
    reveal: bool,
) -> bool {
    let mut changed = false;
    for &index in targets {
        let Some(player) = at.present.players[index] else {
            continue;
        };
        let client = &mut clients[player];
        if know_worn(client, reveal) {
            client.unsaved = true;
            client.send_inventory();
            changed = true;
        }
    }
    changed
}

/// Sets whether everything a player wears is known to be magical or not and
/// blessed, cursed or neither. Whether any changed.
fn know_worn(client: &mut Client, known: bool) -> bool {
    let mut changed = false;
    for item in &mut client.inventory.worn {
        let can_hide = item.can_be_magical() || item.favour.is_some();
        // Conceal hides only what there is to hide: plain things stay known
        // to be plain.
        let wanted = shared::item::Known {
            magic: known || (!can_hide && item.known.magic),
            favour: known || (!can_hide && item.known.favour),
        };
        if item.known != wanted {
            item.known = wanted;
            changed = true;
        }
    }
    changed
}

/// The traps in `cells` (the caster's level's), found with their kinds by a
/// player casting Identify. Whether any was news to them.
pub(super) fn identify_cells(
    clients: &mut [Client],
    caster: &Caster,
    world: &mut ServerWorld,
    cells: &[(i64, i64)],
) -> bool {
    let Who::Player(index) = caster.who else {
        return false;
    };
    let Some(client) = clients.get_mut(index) else {
        return false;
    };
    let Some(visit) = client.visit.as_ref() else {
        return false;
    };
    let kept: Vec<(TrapPlace, (i32, i32))> = cells
        .iter()
        .filter_map(|&cell| visit.trap_cell(cell))
        .collect();
    let mut found: Vec<(TrapPlace, SetTrap)> = Vec::new();
    for (place, cell) in kept {
        let here = (traps_on(world, place).iter()).filter(|trap| trap.at.cell() == cell);
        found.extend(here.map(|trap| (place, trap.clone())));
    }
    let mut news = false;
    for (place, trap) in found {
        news |= client.learn_trap(place, &trap, true);
    }
    news
}
