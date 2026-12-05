//! Pottery's runs (glass and pottery plan PR 4): begun when asked with the
//! order kept, landed by `pottery_land.rs`.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::pottery::{POTTERY_PRACTICE, PotChecked, PotteryOrder};
use shared::protocol::Landed;

use super::shop::{Here, potshop_here};
use super::{begin, fizzled, landed, pottery_land, rolls};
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
    order: &PotteryOrder,
) -> Option<(Here, PotChecked)> {
    let Ok(here) = potshop_here(client, world, order.bench) else {
        debug!("Not at pottery: not at the bench asked for");
        return None;
    };
    let skills = &client.sheet.skills;
    match (client.inventory).check_pottery(order, &here.potshop(), skills) {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not at pottery: {why:?}");
            None
        }
    }
}

/// Pottery asked for with the order kept: a run begins if what is carried
/// and the workshop allow it. Whether the client is still there, and what
/// it cost.
pub(in crate::connections) fn start_pottery(
    client: &mut Client,
    world: &mut ServerWorld,
) -> (bool, u32) {
    let Some(order) = client.glass_pottery.pottery.clone() else {
        return (true, 0);
    };
    let Some((_, checked)) = checked(client, world, &order) else {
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
    let Some((_, checked)) = checked(client, world, &order) else {
        return fizzled(client);
    };
    let Some(made) = pottery_land::land_checked(client, world, &checked, rolls()) else {
        return fizzled(client);
    };
    for tool in checked.parts().tools() {
        practise(client, tool.sub_skill(), POTTERY_PRACTICE, tick);
        let (bench, kind) = (faced_bench(client, order.bench), tool.item());
        wear_tool(client, world, bench, |item| kind == Some(item.kind));
    }
    order.count -= 1;
    let left = order.count;
    if left > 0 {
        super::ask_pottery(client, order);
    }
    landed(client, world, Landed::Pottery { made, left })
}
