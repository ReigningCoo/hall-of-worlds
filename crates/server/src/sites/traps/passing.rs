//! Walking through trapped cells in one move: each cell's traps go off as
//! whoever walks comes into it, as if they had stopped there on the way.

use shared::clearance::cells_passed;
use shared::spot::Spot;

use super::TrapNow;
use super::stepped::{stepped, stepped_on};
use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::moved;

/// `client` walks from where they are to `to`, already checked: the traps in
/// the cells between go off, in order. Where one stops them (held, killed or
/// dropped to another level), the walk ends, and this says whether the client
/// is still there; `None` if they walk on to `to`.
pub(crate) fn stopped_on_the_way(
    client: &mut Client,
    world: &mut ServerWorld,
    to: Spot,
) -> Option<bool> {
    let from = client.visit.as_ref()?.spot();
    for spot in cells_passed(from, to) {
        let trapped = (client.visit.as_ref()).and_then(|visit| visit.trap_cell(spot.cell()));
        let Some((place, cell)) = trapped else {
            continue;
        };
        if stepped_on(world, place, cell).is_empty() {
            continue;
        }
        let stayed = moved(client, spot);
        stepped(client, world);
        let tick = TrapNow::of(world).tick;
        let held = (client.sheet.effects.0.iter()).any(|effect| effect.held_for(tick) > 0);
        let still_there = (client.visit.as_ref()).is_some_and(|visit| visit.spot() == spot);
        if !stayed || held || !still_there {
            return Some(stayed);
        }
    }
    None
}

#[cfg(test)]
#[path = "passing_tests.rs"]
mod tests;
