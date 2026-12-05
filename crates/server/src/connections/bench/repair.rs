//! A player repairing (`Ability::Repair`, durability plan PR 5): the item
//! named in `UseAbility`'s `target` (carried, or a tool on the crafting
//! bench faced), else the one working worst that can be done now
//! (`durability::choose_repair`). `durability::plan_repair` decides the
//! tools, material, how much comes back by the matching sub-skill and the
//! time; a wind-up of that time, sent with the item as its target so the
//! client words its progress bar. When it lands the plan is worked out
//! again from what is there now and carried out (`apply_repair`): the
//! material taken, the item brought back (never past its ceiling), the
//! tools worn, the sub-skill practised. Crafting tools are only cleaned:
//! no skill or material. Moving, being harmed or Esc stop it
//! (`stop_collecting`). Items lying on the ground aren't repaired yet.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::crafting_bench::BenchTools;
use shared::durability::{RepairPlan, apply_repair, choose_repair, plan_repair};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};

use crate::ServerWorld;
use crate::combat::{Act, Pending};
use crate::connections::Client;
use crate::connections::give::practise;
use crate::ids::new_id;
use crate::sites::{BenchKey, bench_tools, keep_bench};

/// Practice a repair gives its sub-skill (Claude's first guess, as a
/// crafting step's).
const REPAIR_PRACTICE: u32 = 20;

/// The crafting bench faced and its tools, if any.
fn bench_here(client: &Client, world: &mut ServerWorld) -> Option<(BenchKey, BenchTools)> {
    let bench = client.visit.as_ref()?.bench_faced(client.heading)?;
    Some((bench.key, bench_tools(world, bench.key, bench.craft)))
}

/// The repair of `item` (or the one chosen) as it would go now.
fn planned(client: &Client, bench: Option<&BenchTools>, item: Option<Id>) -> Option<RepairPlan> {
    let skills = &client.sheet.skills;
    let item = item.or_else(|| choose_repair(&client.inventory, bench, skills))?;
    match plan_repair(&client.inventory, bench, item, skills) {
        Ok(plan) => Some(plan),
        Err(why) => {
            debug!("Not repairing {item:?}: {why:?}");
            None
        }
    }
}

/// Begins repairing `item` (or the one chosen), if it can be done now:
/// whether the client is still there, and what it cost.
pub(in crate::connections) fn start_repair(
    client: &mut Client,
    world: &mut ServerWorld,
    item: Option<Id>,
) -> (bool, u32) {
    let bench = bench_here(client, world);
    let Some(plan) = planned(client, bench.as_ref().map(|(_, tools)| tools), item) else {
        return (true, 0);
    };
    let lands_in = (plan.seconds * ACTION_TICKS_PER_SECOND as u64).max(1);
    let tick = world.action_clock.ticks();
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act: Act::Repair(plan.item),
        lands_at: tick + lands_in,
    });
    let stayed = client.link.send(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::Repair,
        target: Some(plan.item),
        lands_in: lands_in as u32,
        ready_in: lands_in as u32,
    });
    let cost = (lands_in * u64::from(client.speed)).min(u64::from(u32::MAX)) as u32;
    (stayed, cost)
}

/// The wind-up is over: the repair worked out again and carried out, or
/// fizzling if what it needs has gone. `false` if the client has gone.
pub(in crate::connections) fn land_repair(
    client: &mut Client,
    world: &mut ServerWorld,
    item: Id,
) -> bool {
    let mut bench = bench_here(client, world);
    let plan = planned(client, bench.as_ref().map(|(_, tools)| tools), Some(item));
    let tools = bench.as_mut().map(|(_, tools)| tools);
    let done = (plan.as_ref())
        .and_then(|plan| apply_repair(plan, &mut client.inventory, tools, &mut new_id));
    let (Some(plan), Some(done)) = (plan, done) else {
        return client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: Some(item),
            landed: Landed::Fizzled,
        });
    };
    if done.bench
        && let Some((key, tools)) = bench
    {
        keep_bench(world, key, tools);
    }
    let tick = world.action_clock.ticks();
    if let Some(path) = plan.method.sub_skill() {
        practise(client, path, REPAIR_PRACTICE, tick);
    }
    client.unsaved = true;
    client.send_inventory()
        && client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: Some(item),
            landed: Landed::Repaired { now: plan.now },
        })
}
