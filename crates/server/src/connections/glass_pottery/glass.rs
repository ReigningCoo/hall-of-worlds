//! Glassblowing's runs (glass and pottery plan PR 4): begun when asked
//! with the order kept, landed by `glass_land.rs`.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::glassblowing::{GLASS_PRACTICE, GlassChecked, GlassblowingOrder};
use shared::protocol::Landed;

use super::shop::{Here, glassworks_here};
use super::{begin, fizzled, glass_land, landed, rolls};
use crate::ServerWorld;
use crate::combat::Act;
use crate::connections::Client;
use crate::connections::bench::{faced_bench, wear_tool};
use crate::connections::give::practise;

/// The workshop and one run of the kept order checked, or `None` if it
/// can't be run now.
fn checked(
    client: &Client,
    world: &mut ServerWorld,
    order: &GlassblowingOrder,
) -> Option<(Here, GlassChecked)> {
    let Ok(here) = glassworks_here(client, world, order.bench) else {
        debug!("Not glassblowing: not at the Glass Furnace asked for");
        return None;
    };
    let skills = &client.sheet.skills;
    match (client.inventory).check_glassblowing(order, &here.glassworks(), skills) {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not glassblowing: {why:?}");
            None
        }
    }
}

/// Glassblowing asked for with the order kept: a run begins if what is
/// carried and the workshop allow it. Whether the client is still there,
/// and what it cost.
pub(in crate::connections) fn start_glass(
    client: &mut Client,
    world: &mut ServerWorld,
) -> (bool, u32) {
    let Some(order) = client.glass_pottery.glass.clone() else {
        return (true, 0);
    };
    let Some((_, checked)) = checked(client, world, &order) else {
        client.glass_pottery.glass = None;
        return (true, 0);
    };
    let lands_in = checked.ticks(&client.sheet.skills);
    begin(
        client,
        world,
        (Ability::Glassblowing, Act::Glassblow),
        lands_in,
    )
}

/// A run's wind-up is over: what it makes from what is still carried, or
/// nothing if that changed; the next run asked for if any are left.
/// `false` if the client has gone.
pub(in crate::connections) fn land_glass(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(mut order) = client.glass_pottery.glass.take() else {
        return true;
    };
    let Some((_, checked)) = checked(client, world, &order) else {
        return fizzled(client);
    };
    let Some(made) = glass_land::land_checked(client, world, &checked, rolls()) else {
        return fizzled(client);
    };
    for tool in checked.tools() {
        practise(client, tool.sub_skill(), GLASS_PRACTICE, tick);
        let (bench, kind) = (faced_bench(client, order.bench), tool.item());
        wear_tool(client, world, bench, |item| kind == Some(item.kind));
    }
    order.count -= 1;
    let left = order.count;
    if left > 0 {
        super::ask_glass(client, order);
    }
    landed(client, world, Landed::Glass { made, left })
}
