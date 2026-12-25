//! Removing effects landing on creatures (magic plan PR 12): Poison reversed
//! cures, Curse reversed lifts a Curse and the curses on what a player wears,
//! Illusion reversed ends Illusions, Warding reversed dispels every spell's
//! effect. Never resisted: taking a spell away needs no contest. Void alone
//! dispels, a cast's time off the spell effect ending soonest for each Void
//! (`spell::dispel`). A paralysis taken off, or cut short, gives back the
//! time still owed for it (`Client::let_go`).

use shared::bonus::paralysed_for;
use shared::item::Favour;
use shared::spell::Ends;

use super::super::Client;
use super::effects::Landing;
use crate::ServerWorld;
use crate::entities::{dispel_mob_spells, end_mob_spells};

/// `ends` takes its effects off each target. Whether any were.
pub(super) fn end_on_targets(
    clients: &mut [Client],
    world: &mut ServerWorld,
    at: &Landing,
    targets: &[usize],
    ends: Ends,
) -> bool {
    let mut changed = false;
    for &index in targets {
        changed |= match at.present.players[index] {
            Some(player) => end_on_player(&mut clients[player], ends, at.tick),
            None => (at.place).is_some_and(|place| {
                end_mob_spells(world, place, at.present.ids[index], ends, at.tick)
            }),
        };
    }
    changed
}

/// `voids` Voids dispel each target's spells (`spell::dispel`). Whether
/// anything was.
pub(super) fn dispel_on_targets(
    clients: &mut [Client],
    world: &mut ServerWorld,
    at: &Landing,
    targets: &[usize],
    voids: u32,
) -> bool {
    let mut changed = false;
    for &index in targets {
        changed |= match at.present.players[index] {
            Some(player) => {
                let client = &mut clients[player];
                let held = paralysed_for(&client.sheet.effects.0, at.tick);
                let (sheet, situation) = client.sheet_and_situation();
                let done = sheet.dispel_stacks(voids, situation, at.tick);
                if done {
                    client.let_go(held, at.tick);
                    told(client, at.tick);
                }
                done
            }
            None => (at.place).is_some_and(|place| {
                dispel_mob_spells(world, place, at.present.ids[index], voids, at.tick)
            }),
        };
    }
    changed
}

/// Ends `ends`'s effects on a player (a chill dispelled, their speed back),
/// and lifts curses from what they wear. Whether anything was.
fn end_on_player(client: &mut Client, ends: Ends, tick: u64) -> bool {
    let held = paralysed_for(&client.sheet.effects.0, tick);
    let (sheet, situation) = client.sheet_and_situation();
    let mut changed = sheet.end_effects(ends, situation, tick);
    client.let_go(held, tick);
    if ends == Ends::Curse {
        changed |= lift_curses(client);
    }
    if !changed {
        return false;
    }
    told(client, tick);
    true
}

/// After a player's spells changed: their attributes and speed again, kept
/// and sent.
fn told(client: &mut Client, tick: u64) {
    client.refresh_attributes(tick);
    client.update_speed(tick);
    client.unsaved = true;
    client.send_sheet(tick);
    client.send_vitals(tick);
}

/// Takes the curse off everything a player wears, now known not to be
/// cursed. Whether any was.
fn lift_curses(client: &mut Client) -> bool {
    let mut lifted = false;
    for item in &mut client.inventory.worn {
        if item.favour == Some(Favour::Cursed) {
            item.favour = None;
            item.known.favour = true;
            lifted = true;
        }
    }
    if lifted {
        client.send_inventory();
    }
    lifted
}

#[cfg(test)]
mod tests;
