//! A hireling asked to repair (companions' home plan PR 11): one of its own
//! things, or one its owner carries and hands it for the work, by the
//! durability rules and its own skill sheet, with tools and materials from
//! its pack, borrowed from the owner's room chest at the inn (as
//! `mending.rs`), and the bench it faces or a town's Forge. The owner's
//! thing comes back mended; nothing else of theirs is used.

use super::CompanionRefusal;
use super::mending::with_borrowed;
use crate::crafting_bench::BenchTools;
use crate::durability::{RepairPlace, RepairPlan, RepairRefused, apply_repair, plan_repair};
use crate::id::Id;
use crate::item::{Inventory, Item, Placed, Rotation};
use crate::skill::Skills;

/// What a hireling works with for one repair.
#[derive(Clone, Copy, Debug)]
pub struct WorkBench<'a> {
    pub gear: &'a Inventory,
    /// What lies in the owner's room chest (nothing away from the inn).
    pub chest: &'a [Item],
    /// The owner's thing to mend, handed over for the work.
    pub theirs: Option<&'a Item>,
    pub place: RepairPlace<'a>,
    pub skills: &'a Skills,
}

/// One repair done: its gear after, what became of each thing borrowed from
/// the chest (`None`: used up) and the owner's thing, mended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkRepaired {
    pub plan: RepairPlan,
    pub gear: Inventory,
    pub chest: Vec<(Id, Option<Item>)>,
    pub theirs: Option<Item>,
}

impl WorkBench<'_> {
    /// Its gear with the chest's tools and the owner's thing laid in.
    fn work(&self) -> (Inventory, Vec<Id>) {
        let (mut work, borrowed) = with_borrowed(self.gear, self.chest);
        if let Some(theirs) = self.theirs {
            work.items.push(Placed {
                item: theirs.clone(),
                x: 0,
                y: 0,
                rotation: Rotation::default(),
            });
        }
        (work, borrowed)
    }

    /// What it has to hand for the work: its gear, the chest's tools and the
    /// owner's thing.
    pub fn to_hand(&self) -> Inventory {
        self.work().0
    }

    /// The repair it would do of `item` (the owner's thing when given, its
    /// own worst with `None`).
    pub fn plan(&self, item: Option<Id>) -> Result<RepairPlan, CompanionRefusal> {
        let (work, _) = self.work();
        let item = item.or(self.theirs.map(|theirs| theirs.id));
        let Some(item) = item else {
            let place = RepairPlace {
                bench: self.place.bench,
                town_forge: self.place.town_forge,
                lying: &[],
            };
            let own = super::mending::next_mending(self.gear, self.chest, self.skills);
            return own
                .or_else(|| worst_here(self.gear, &work, &place, self.skills))
                .ok_or(CompanionRefusal::NothingToRepair);
        };
        plan_repair(&work, &self.place, item, self.skills).map_err(|why| match why {
            RepairRefused::NothingToRepair | RepairRefused::CantRepair => {
                CompanionRefusal::NothingToRepair
            }
            _ => CompanionRefusal::LacksThings,
        })
    }

    /// Does the repair planned: `None` if it can't be done now.
    pub fn repair(
        &self,
        plan: &RepairPlan,
        bench: Option<&mut BenchTools>,
        new_id: &mut impl FnMut() -> Id,
    ) -> Option<WorkRepaired> {
        let (mut work, borrowed) = self.work();
        apply_repair(plan, &mut work, bench, None, new_id)?;
        let mut take = |id: Id| {
            let at = work.items.iter().position(|placed| placed.item.id == id);
            at.map(|at| work.items.remove(at).item)
        };
        let theirs = self.theirs.and_then(|theirs| take(theirs.id));
        let chest = borrowed.into_iter().map(|id| (id, take(id))).collect();
        Some(WorkRepaired {
            plan: plan.clone(),
            gear: work,
            chest,
            theirs,
        })
    }
}

/// Its own worst thing that can be mended with the bench or town's Forge
/// too (what `next_mending` can't do without them).
fn worst_here(
    gear: &Inventory,
    work: &Inventory,
    place: &RepairPlace,
    skills: &Skills,
) -> Option<RepairPlan> {
    (crate::durability::repairable(gear, place).into_iter())
        .filter(|found| found.at == crate::durability::RepairAt::Carried)
        .filter_map(|found| {
            let plan = plan_repair(work, place, found.item.id, skills).ok()?;
            Some((found.item.condition.effectiveness(), plan))
        })
        .min_by_key(|(effectiveness, _)| *effectiveness)
        .map(|(_, plan)| plan)
}

#[cfg(test)]
mod tests;
