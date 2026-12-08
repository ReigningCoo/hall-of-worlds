//! Picking takes its time first (action feedback plan PR 3): a `Pick` with
//! something there in reach says it has begun (`PickNews::Started`, with how
//! long), spends the time (`pick_cost`, two steps), and the harvest itself
//! (`pick_fruit::pick`) waits at the front of the queue until the time has
//! passed, so the client can show a bar until what was picked arrives.
//! Anything plainly refused (nothing there, out of reach) is refused at once,
//! costing nothing, as before.

use shared::protocol::{Busy, PickNews, ServerMessage};

use super::super::Client;
use super::super::action::Action;
use super::super::pick_fruit::pick;
use super::pick_cost;
use crate::ServerWorld;
use crate::combat::ticks_for;

/// Begins picking at `(x, y)`, or refuses it at once. Whether the client is
/// still there, and what it cost.
pub(in crate::connections) fn start_pick(
    client: &mut Client,
    world: &mut ServerWorld,
    x: i64,
    y: i64,
) -> (bool, u32) {
    if !something_in_reach(client, x, y) {
        // Its own refusal, saying why.
        return pick(client, world, x, y);
    }
    client.waiting.push_front(Action::Picking { x, y });
    let takes = ticks_for(pick_cost(), client.speed) as u32;
    let started = ServerMessage::Pick(PickNews::Started { x, y, takes });
    let told = client.link.send(&started) && client.tell_busy(Busy::Pick, takes);
    (told, pick_cost())
}

/// The harvest, its time already spent.
pub(in crate::connections) fn pick_now(
    client: &mut Client,
    world: &mut ServerWorld,
    x: i64,
    y: i64,
) -> (bool, u32) {
    (pick(client, world, x, y).0, 0)
}

/// Whether a herb patch, fruit plant, vegetable or fungus is at `(x, y)`,
/// beside or under the player.
fn something_in_reach(client: &Client, x: i64, y: i64) -> bool {
    let Some(visit) = &client.visit else {
        return false;
    };
    let (px, py) = visit.position();
    let there = visit.herb_at(x, y).is_some()
        || visit.fruit_at(x, y).is_some()
        || visit.vegetable_at(x, y).is_some()
        || visit.fungus_at(x, y).is_some();
    there && (x - px).abs().max((y - py).abs()) <= 1
}
