//! Every item carried, worn or held, for repair to choose from and find its
//! tools among: the own grid and every bag's inside, what is worn (weapons
//! held too) and what hangs at the belt, with their insides. Each item of
//! a stack is given by itself; quest items are left out.

use crate::item::{Inventory, Item, Placed};

/// Every item carried, worn or held (see the module's note).
pub(super) fn every_item(carried: &Inventory) -> Vec<&Item> {
    fn search<'a>(placed: &'a [Placed], found: &mut Vec<&'a Item>) {
        for placed in placed {
            found.push(&placed.item);
            search(&placed.item.contents, found);
        }
    }
    let mut found = Vec::new();
    search(&carried.items, &mut found);
    for worn in carried.worn.iter().chain(&carried.bag_slots) {
        found.push(worn);
        search(&worn.contents, &mut found);
    }
    found.retain(|stack| !stack.holds_quest_item());
    found.into_iter().flat_map(Item::members).collect()
}
