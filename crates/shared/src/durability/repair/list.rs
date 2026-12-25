//! What the Repair panel lists (durability plan PR 6): every item that can
//! be repaired or cleaned (a way of mending it, and below its ceiling),
//! carried, worn, on the bench faced or lying in reach, whatever is to hand
//! for it now.

use super::every::every_item;
use super::{RepairAt, RepairPlace, method};
use crate::id::Id;
use crate::item::{Inventory, Item};

/// One item the panel lists.
#[derive(Clone, Copy, Debug)]
pub struct Repairable<'a> {
    pub item: &'a Item,
    pub at: RepairAt,
    /// Worn, held or hung at the belt itself (not inside a bag).
    pub worn: bool,
}

/// Whether `item` has something to mend: a way of mending it and wear
/// below its ceiling (decay is never undone).
pub fn needs_repair(item: &Item) -> bool {
    method(item).is_some() && item.condition.now < item.condition.ceiling
}

/// Every item that can be repaired or cleaned, carried (worn first as
/// found), then the bench's tools, then those lying in reach.
pub fn repairable<'a>(carried: &'a Inventory, place: &RepairPlace<'a>) -> Vec<Repairable<'a>> {
    let worn: Vec<Id> = (carried.worn.iter().chain(&carried.bag_slots))
        .flat_map(|item| item.members().map(|one| one.id))
        .collect();
    let carried = every_item(carried).into_iter().map(|item| Repairable {
        item,
        at: RepairAt::Carried,
        worn: worn.contains(&item.id),
    });
    let elsewhere = |at| {
        move |item| Repairable {
            item,
            at,
            worn: false,
        }
    };
    let bench = place.bench_tools().iter().map(elsewhere(RepairAt::Bench));
    let lying = place.lying_items().map(elsewhere(RepairAt::Lying));
    (carried.chain(bench).chain(lying))
        .filter(|found| needs_repair(found.item))
        .collect()
}
