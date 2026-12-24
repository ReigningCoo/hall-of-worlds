//! Stand-ins (companions' home plan PR 12a): a hireling asked to work at a
//! craft is shown the order its owner would send for themselves, naming the
//! owner's own things. Each run, every item it names is the hireling's if it
//! carries it or it lies in the hireling's reach; otherwise the hireling
//! uses one of its own things standing in for the owner's (`stands_in`):
//! alike in everything but quality, condition, how many or how much there
//! is, green wood's clocks and the work done on a blank so far. The best quality is taken first, each thing once while
//! another will do. Claude's choice (to confirm): the owner shows a sample.

use crate::craft::WorkHistory;
use crate::id::Id;
use crate::item::{Inventory, Item, Placed, Quality};
use crate::item_form::ItemForm;

/// An order whose items can be stood in for: every item id it names.
pub trait NamesItems {
    fn names_mut(&mut self) -> Vec<&mut Id>;
}

/// Whether `item` can stand in for `pattern`.
pub fn stands_in(pattern: &Item, item: &Item) -> bool {
    pattern.kind == item.kind && plain(pattern) == plain(item)
}

/// An item with what doesn't matter to a stand-in left out.
fn plain(item: &Item) -> Item {
    let mut copy = item.as_compared();
    copy.quality = None;
    copy.count = 1;
    copy.condition = Default::default();
    copy.contents.clear();
    match &mut copy.form {
        Some(ItemForm::Stock(stock)) => {
            stock.grams = 0;
            if let Some(cut) = &mut stock.wood {
                cut.green_day = None;
            }
        }
        Some(ItemForm::Log(log)) => log.green_day = None,
        // A blank or Greenware by what it becomes, not by how it was made.
        Some(ItemForm::Work(work)) => {
            work.rolls = None;
            work.grams = 0;
            work.materials = Quality::Common;
            work.history = WorkHistory::default();
        }
        _ => {}
    }
    copy
}

/// Every item carried (in the grid, in bags tied or worn), not worn things
/// themselves nor the bin.
pub fn carried_items(inventory: &Inventory) -> Vec<&Item> {
    fn walk<'a>(placed: &'a [Placed], into: &mut Vec<&'a Item>) {
        for one in placed {
            into.push(&one.item);
            walk(&one.item.contents, into);
        }
    }
    let mut found = Vec::new();
    walk(&inventory.items, &mut found);
    for holder in inventory.worn.iter().chain(&inventory.bag_slots) {
        walk(&holder.contents, &mut found);
    }
    found
}

/// `order` with each item it names made the hireling's: kept if `own`
/// carries it or `lying` says it lies in reach, else its pattern (by id in
/// `patterns`) stood in for from `own`. `None` if one has no stand-in.
pub fn with_stand_ins<O: NamesItems + Clone>(
    order: &O,
    patterns: &[Item],
    own: &Inventory,
    mut lying: impl FnMut(Id) -> bool,
) -> Option<O> {
    let mut order = order.clone();
    let carried = carried_items(own);
    let mut used: Vec<Id> = Vec::new();
    for id in order.names_mut() {
        if own.carried_piece(*id).is_some() || lying(*id) {
            used.push(*id);
            continue;
        }
        let pattern = patterns.iter().find(|pattern| pattern.id == *id)?;
        let mut fits: Vec<&&Item> = (carried.iter())
            .filter(|item| stands_in(pattern, item))
            .collect();
        fits.sort_by_key(|item| (std::cmp::Reverse(item.quality), item.id));
        let pick = (fits.iter().find(|item| !used.contains(&item.id))).or_else(|| fits.first())?;
        *id = pick.id;
        used.push(pick.id);
    }
    Some(order)
}

#[cfg(test)]
mod tests;
