//! Pottery's runs (glass and pottery plan PR 4): begun when asked with the
//! order kept, landed by `pottery_land.rs`.

use shared::ability::Ability;
use shared::protocol::Landed;

use super::run::{check_pottery, pottery_run};
use super::{begin, fizzled, landed};
use crate::ServerWorld;
use crate::combat::Act;
use crate::connections::Client;
use crate::connections::stand::Stand;

/// Pottery asked for with the order kept: a run begins if what is
/// carried and the workshop allow it. Whether the client is still there,
/// and what it cost.
pub(in crate::connections) fn start_pottery(
    client: &mut Client,
    world: &mut ServerWorld,
) -> (bool, u32) {
    let Some(order) = client.glass_pottery.pottery.clone() else {
        return (true, 0);
    };
    let Some((_, checked)) = check_pottery(Stand::of(client), client, world, &order) else {
        client.glass_pottery.pottery = None;
        return (true, 0);
    };
    let lands_in = checked.ticks(&client.sheet.skills);
    begin(client, world, (Ability::Pottery, Act::Pottery), lands_in)
}

/// A run's wind-up is over: what it makes from what is still carried, or
/// nothing if that changed; the next run asked for if any are left.
/// `false` if the client has gone.
pub(in crate::connections) fn land_pottery(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(mut order) = client.glass_pottery.pottery.take() else {
        return true;
    };
    let ran = check_pottery(Stand::of(client), client, world, &order)
        .and_then(|(here, checked)| pottery_run(client, world, (&here, &checked), tick));
    let Some(made) = ran else {
        return fizzled(client);
    };
    order.count -= 1;
    let left = order.count;
    if left > 0 {
        super::ask_pottery(client, order);
    }
    landed(client, world, Landed::Pottery { made, left })
}
