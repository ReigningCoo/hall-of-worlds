//! "Also here": the other things at the point (a bag on a door's cell, a
//! creature on stairs), as a group whose submenu switches the menu to them.

use bevy::prelude::*;

use crate::common::{FabIcon, FabItem, FabMenu, FabThing, fab_slot};

/// The group item's key, and its items' start.
const GROUP: &str = "also";
const ITEM: &str = "also.";

/// An icon for each kind of thing.
fn icon(thing: FabThing) -> &'static str {
    match thing {
        FabThing::Ground => "skoll/footsteps",
        FabThing::Creature(_) | FabThing::Token(_) => "delapouite/eye-target",
        FabThing::Bag(_) | FabThing::Item(_) => "delapouite/basket",
        FabThing::Place => "delapouite/flag-objective",
        FabThing::Sky => "lorc/third-eye",
    }
}

/// Offers the other things, if there are any.
pub fn offer_also_here(mut menu: ResMut<FabMenu>) {
    let Some(open) = &menu.open else {
        return;
    };
    let others: Vec<FabItem> = (open.things.iter().enumerate())
        .filter(|(index, _)| *index != open.chosen)
        .map(|(index, thing)| {
            let key = format!("{ITEM}{index}");
            let item = FabItem::new(
                key,
                FabIcon::Icon(icon(thing.thing)),
                &thing.name,
                index as u16,
            );
            item.in_group(GROUP)
        })
        .collect();
    if others.is_empty() {
        return;
    }
    let group = FabIcon::Icon("delapouite/stack");
    menu.offer(FabItem::new(GROUP, group, "Also here", fab_slot::ALSO_HERE));
    for item in others {
        menu.offer(item);
    }
}

/// Switches the menu to the thing an "Also here" item is: `true` if `key` was one.
pub fn switch(key: &str, menu: &mut FabMenu) -> bool {
    let Some(index) = key.strip_prefix(ITEM).and_then(|n| n.parse::<usize>().ok()) else {
        return false;
    };
    if let Some(open) = &mut menu.open
        && index < open.things.len()
    {
        open.chosen = index;
    }
    true
}
