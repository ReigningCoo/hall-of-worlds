//! A repair carried out (`apply_repair`): its material taken, the item
//! brought back to the plan's condition (never above its ceiling, which
//! repair never lowers), and its tools worn a step's use.

use super::{RepairAt, RepairPlan, RepairTool};
use crate::crafting_bench::BenchTools;
use crate::id::Id;
use crate::item::{Inventory, Item};
use crate::item_form::ItemForm;

use super::super::Condition;

/// What a repair changed, for the server to keep and tell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Repaired {
    /// What is carried changed.
    pub carried: bool,
    /// The bench's tools changed.
    pub bench: bool,
    /// The item lying in reach changed.
    pub lying: bool,
}

impl Item {
    /// Brought back to `now`, kept under its ceiling. Whether it changed.
    pub fn mend(&mut self, now: u16) -> bool {
        let mended = Condition::new(now.max(self.condition.now), self.condition.ceiling);
        let changed = mended != self.condition;
        self.condition = mended;
        changed
    }
}

/// Carries out `plan`, checked just before (`plan_repair`), on what is
/// carried, the bench faced and the item lying in reach it names (if it is
/// one): `None` if what it uses has gone after all.
pub fn apply_repair(
    plan: &RepairPlan,
    carried: &mut Inventory,
    mut bench: Option<&mut BenchTools>,
    lying: Option<&mut Item>,
    new_id: &mut impl FnMut() -> Id,
) -> Option<Repaired> {
    let mut done = Repaired::default();
    // Its material isn't used if the item has gone.
    if plan.at == RepairAt::Carried {
        carried.find_within(plan.item)?;
    }
    if let Some((piece, grams)) = plan.material {
        use_material(carried, piece, grams, new_id)?;
        done.carried = true;
    }
    let mended = match plan.at {
        RepairAt::Carried => (carried.find_stacked_mut(plan.item)).map(|item| item.mend(plan.now)),
        RepairAt::Bench => (bench.as_deref_mut())
            .and_then(|tools| {
                tools
                    .tools_mut()
                    .iter_mut()
                    .find(|tool| tool.id == plan.item)
            })
            .map(|tool| tool.mend(plan.now)),
        RepairAt::Lying => {
            (lying.filter(|item| item.id == plan.item)).map(|item| item.mend(plan.now))
        }
    };
    match plan.at {
        RepairAt::Carried => done.carried |= mended?,
        RepairAt::Bench => done.bench |= mended?,
        RepairAt::Lying => done.lying |= mended?,
    }
    for tool in &plan.tools {
        match *tool {
            RepairTool::Carried(id) => {
                let amount = carried.find_within(id).map_or(0, Item::tool_wear);
                done.carried |= carried.wear_down(id, amount);
            }
            RepairTool::Bench(kind) => {
                let worn = bench
                    .as_deref_mut()
                    .is_some_and(|tools| tools.wear_tool(|item| item.kind == kind));
                done.bench |= worn;
            }
            // A town's Forge's tools never wear.
            RepairTool::Town(_) => {}
        }
    }
    Some(done)
}

impl Inventory {
    /// The carried item `mended` was, on a stack or not, brought to its
    /// condition: a hireling mended it apart (`companion::work_repair`).
    /// Whether it is still carried.
    pub fn keep_mended(&mut self, mended: &Item) -> bool {
        let carried = self.find_stacked_mut(mended.id);
        carried
            .map(|item| item.condition = mended.condition)
            .is_some()
    }
}

/// Takes `grams` off the carried piece `piece` (stock or a smith's work
/// piece), the whole piece when that is all of it. `None` if it holds less.
fn use_material(
    carried: &mut Inventory,
    piece: Id,
    grams: u32,
    new_id: &mut impl FnMut() -> Id,
) -> Option<()> {
    let item = carried.find_mut(piece)?;
    let have = match &mut item.form {
        Some(ItemForm::Stock(form)) => &mut form.grams,
        Some(ItemForm::Work(form)) => &mut form.grams,
        _ => return None,
    };
    if *have < grams {
        return None;
    }
    if *have > grams {
        *have -= grams;
        return Some(());
    }
    carried.take_one(piece, new_id).map(|_| ())
}
