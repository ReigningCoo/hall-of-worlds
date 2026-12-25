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
//! (`stop_collecting`). Items lying in reach are repaired where they lie
//! (named by the target), and a town's virtual Forge lends its Grindstone
//! and Anvil (durability plan PR 6).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::crafting_bench::{BenchTools, town_forge};
use shared::durability::{RepairPlace, RepairPlan, apply_repair, choose_repair, plan_repair};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::item::Item;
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

/// What else is here: the bench, whether in a town (its Forge), and
/// `item` if it lies in reach, as owned values `RepairPlace` borrows.
struct Here {
    bench: Option<(BenchKey, BenchTools)>,
    town: bool,
    lying: Vec<Item>,
}

impl Here {
    fn find(client: &Client, world: &mut ServerWorld, item: Option<Id>) -> Self {
        let carried = item.is_some_and(|id| client.inventory.find_within(id).is_some());
        let lying = item
            .filter(|_| !carried)
            .and_then(|id| crate::ground::lying_stack(client, world, id).ok());
        let site = client.visit.as_ref().and_then(|visit| visit.site());
        Self {
            bench: bench_here(client, world),
            town: site.is_some_and(|site| town_forge(site.kind())),
            lying: lying.into_iter().collect(),
        }
    }

    fn place(&self) -> RepairPlace<'_> {
        RepairPlace {
            bench: self.bench.as_ref().map(|(_, tools)| tools),
            town_forge: self.town,
            lying: &self.lying,
        }
    }
}

/// The repair of `item` (or the one chosen) as it would go now.
fn planned(client: &Client, place: &RepairPlace, item: Option<Id>) -> Option<RepairPlan> {
    let skills = &client.sheet.skills;
    let item = item.or_else(|| choose_repair(&client.inventory, place, skills))?;
    match plan_repair(&client.inventory, place, item, skills) {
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
    let here = Here::find(client, world, item);
    let Some(plan) = planned(client, &here.place(), item) else {
        return (true, 0);
    };
    let lands_in = (plan.seconds * ACTION_TICKS_PER_SECOND as u64).max(1);
    let tick = world.action_clock.ticks();
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act: Act::Repair(plan.item),
        lands_at: tick + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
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
    let mut here = Here::find(client, world, Some(item));
    let plan = planned(client, &here.place(), Some(item));
    let tools = here.bench.as_mut().map(|(_, tools)| tools);
    let lying = here.lying.first_mut();
    let done = (plan.as_ref())
        .and_then(|plan| apply_repair(plan, &mut client.inventory, tools, lying, &mut new_id));
    let (Some(plan), Some(done)) = (plan, done) else {
        return client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: Some(item),
            landed: Landed::Fizzled,
        });
    };
    if done.bench
        && let Some((key, tools)) = here.bench
    {
        keep_bench(world, key, tools);
    }
    if done.lying
        && let Some(mended) = here.lying.pop()
    {
        crate::ground::replace_lying(client, world, mended);
        client.ground_told.again = true;
    }
    let tick = world.action_clock.ticks();
    if let Some(path) = plan.method.sub_skill() {
        practise(client, path, REPAIR_PRACTICE, tick);
    }
    client.unsaved = true;
    client.update_speed(tick);
    client.send_inventory()
        && client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: Some(item),
            landed: Landed::Repaired { now: plan.now },
        })
}
