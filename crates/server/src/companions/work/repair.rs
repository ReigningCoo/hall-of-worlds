//! A hireling repairing (`shared::companion::work_repair`): one of its own
//! things, or one its owner carries and hands it for the work, with tools
//! and materials from its pack, the owner's room chest at the inn (as its
//! repairs there, `mending.rs`), the bench it faces or a town's Forge. Its
//! owner's thing is only taken while they share a level, and goes straight
//! back mended.

use shared::companion::Worked;
use shared::crafting_bench::{BenchTools, town_forge};
use shared::durability::{RepairPlace, RepairPlan};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::item::Item;
use shared::skill::SkillId;

use super::hands::HirelingHands;
use super::run::{Begun, Place};
use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;
use crate::sites::{BenchKey, bench_tools, keep_bench};

/// Practice a repair gives its sub-skill (as a player's).
const REPAIR_PRACTICE: u32 = 20;

/// What a hireling works with besides its pack, owned for `RepairPlace`.
struct Here {
    hands: HirelingHands,
    chest: Vec<Item>,
    theirs: Option<Item>,
    bench: Option<(BenchKey, BenchTools)>,
    town: bool,
}

impl Here {
    fn find(client: &mut Client, world: &mut ServerWorld, i: usize, place: Place) -> Option<Self> {
        let hands = HirelingHands::of(client, world, i)?;
        let save = &client.companions.kept[i].save;
        let at_inn = save.at_inn || save.waiting;
        let who = save.companion.id;
        let chest = match at_inn {
            true => super::super::mending::chest_items(client, world),
            false => Vec::new(),
        };
        let item = match client.companions.kept[i].work.as_ref()?.work.task {
            shared::companion::Task::Repair { item } => item,
            _ => return None,
        };
        let mut here = Self {
            hands,
            chest,
            theirs: None,
            bench: None,
            town: false,
        };
        if let Place::Here(level) = place {
            // By itself, if it is on a stack.
            let theirs = item.and_then(|id| client.inventory.find_within(id));
            here.theirs = theirs.map(Item::alone);
            let (spot, heading, _) = world.at_work(level, who)?;
            let visit = client.visit.as_ref();
            let bench = visit.and_then(|visit| visit.bench_faced_from(spot, heading));
            here.bench = bench.map(|bench| (bench.key, bench_tools(world, bench.key, bench.craft)));
            let site = visit.and_then(|visit| visit.site());
            here.town = site.is_some_and(|site| town_forge(site.kind()));
        }
        Some(here)
    }

    fn bench(&self) -> shared::companion::work_repair::WorkBench<'_> {
        shared::companion::work_repair::WorkBench {
            gear: &self.hands.gear,
            chest: &self.chest,
            theirs: self.theirs.as_ref(),
            place: RepairPlace {
                bench: self.bench.as_ref().map(|(_, tools)| tools),
                town_forge: self.town,
                lying: &[],
            },
            skills: &self.hands.skills,
        }
    }

    /// The repair of `item` (its own worst with `None`) as it would go now.
    fn plan(&self, item: Option<Id>) -> Option<RepairPlan> {
        self.bench().plan(item).ok()
    }
}

/// The repair's time, if it can be done now.
pub(super) fn begin(
    client: &mut Client,
    world: &mut ServerWorld,
    i: usize,
    place: Place,
    item: Option<Id>,
) -> Option<Begun> {
    let here = Here::find(client, world, i, place)?;
    let plan = here.plan(item)?;
    let ticks = (plan.seconds * ACTION_TICKS_PER_SECOND as u64).max(1);
    Some(Begun { ticks })
}

/// The repair landed: worked out again from what is there now and done.
pub(super) fn land(
    client: &mut Client,
    world: &mut ServerWorld,
    i: usize,
    place: Place,
    (item, tick): (Option<Id>, u64),
) -> Option<Worked> {
    let mut here = Here::find(client, world, i, place)?;
    let plan = here.plan(item)?;
    let mut tools = here.bench.as_ref().map(|(_, tools)| tools.clone());
    let done = here.bench().repair(&plan, tools.as_mut(), &mut new_id)?;
    if let (Some(tools), Some((key, _))) = (tools, here.bench.take()) {
        keep_bench(world, key, tools);
    }
    if !done.chest.is_empty() {
        let back = |stored: &mut shared::chest::Stored| {
            super::super::mending::put_back(stored, &done.chest)
        };
        if super::super::chest_pay::with_own_chest(client, world, back) != Some(true) {
            return None;
        }
    }
    let yours = done.theirs.is_some();
    if let Some(mended) = done.theirs {
        client.inventory.keep_mended(&mended);
        client.unsaved = true;
    }
    let skill = plan.method.sub_skill().and_then(SkillId::find);
    let practised: Vec<_> = skill
        .map(|skill| (skill, REPAIR_PRACTICE))
        .into_iter()
        .collect();
    super::keep_worked(client, world, i, done.gear, &practised, tick);
    Some(Worked::Repaired {
        item: plan.item,
        now: plan.now,
        yours,
    })
}
