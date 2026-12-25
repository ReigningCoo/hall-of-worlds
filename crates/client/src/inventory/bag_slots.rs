//! The belt's bag slots, under the hands in the Held column (owner, 2026-11-15):
//! as many show as the worn belt gives (`Inventory::bag_slot_count`), two to a
//! row, none without a belt. An empty bag that can go on a belt is dropped on
//! one to tie it (`TieBag`); its inside then adds to the end of the own grid.
//! Dragged off into a grid, it is untied (`MoveItem`), if the cells it adds are
//! empty. Below them, with any belt, its two places for sheaths, scabbards
//! and frogs (`shared::sheath`), numbered on from the bag slots here
//! (`split_place`). A press on a full one picks up its weapon (`drawn_from`),
//! to draw it into a hand; a weapon let go on one goes in (`hold_items/aim.rs`).

use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Holder, Inventory, MoveRefused};

use super::hold::{Held, Target};
use super::panels::ItemCell;
use super::{Carried, Holding};
use crate::dom::{Dom, SlotShown, SlotThing};

mod place;
pub(super) use place::{belt_place, belt_refusal, ties_to_belt};

/// As many slots as the best belt gives (Artifact): the markup has this many.
pub(super) const MOST_SLOTS: usize = 6;

/// The places for weapons' holders hung from the belt, after the bag slots.
pub(super) const HANG_PLACES: usize = shared::sheath::HUNG_MOST;

/// The picture in an empty slot, saying a bag goes there, and in an empty
/// place for a sheath.
const EMPTY_ICON: &str = "icons/lorc/swap-bag.png";
const EMPTY_HANG_ICON: &str = "icons/delapouite/scabbard.png";

/// What the empty slot's (white) icon is drawn in: the bin's ink, faint.
const EMPTY_TINT: Color = Color::srgba(0.24, 0.16, 0.08, 0.55);

/// The picture in an empty slot, loaded once.
#[derive(Resource)]
pub(super) struct EmptyIcon(Handle<Image>, Handle<Image>);

impl FromWorld for EmptyIcon {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self(assets.load(EMPTY_ICON), assets.load(EMPTY_HANG_ICON))
    }
}

/// On a bag slot (counting from 0, then the hung places on from those:
/// `split_place`) and what is drawn in it: dropping here ties a bag to the belt.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct BagSlotNode(pub u8);

/// The place named so in the clothes' markup (`bag0` to `bag5`, `hang0` and
/// `hang1`).
pub(super) fn bag_slot_named(name: &str) -> Option<u8> {
    if let Some(hang) = name.strip_prefix("hang") {
        let slot: u8 = hang.parse().ok()?;
        return ((slot as usize) < HANG_PLACES).then_some(MOST_SLOTS as u8 + slot);
    }
    let slot: u8 = name.strip_prefix("bag")?.parse().ok()?;
    ((slot as usize) < MOST_SLOTS).then_some(slot)
}

/// Whether a place is a hung one, and its slot among its own kind.
pub(super) fn split_place(place: u8) -> (bool, u8) {
    match (place as usize).checked_sub(MOST_SLOTS) {
        Some(hung) => (true, hung as u8),
        None => (false, place),
    }
}

/// Whether this carried thing could be tied to this place: a sheath only to
/// a hung one, anything else only to a bag slot.
pub(super) fn check_place(carried: &Inventory, id: Id, place: u8) -> Result<(), MoveRefused> {
    let (hangs, slot) = split_place(place);
    let item = carried.find(id).ok_or(MoveRefused::NoSuchItem)?;
    if shared::item::hangs_from_belt(item) != hangs {
        return Err(MoveRefused::NotForBelt);
    }
    carried.check_tie(id, slot)
}

/// What a press on this cell picks up: on a holder hung at the belt with a
/// weapon in it, the weapon (leatherwork plan PR 2: drawn by dragging it to a
/// hand, quickly), by its first cell; else the cell itself.
pub(super) fn drawn_from(carried: &Inventory, cell: ItemCell) -> ItemCell {
    let Some(weapon) = carried.sheathed_in(cell.id) else {
        return cell;
    };
    let Some((_, placed)) = carried.placed(weapon.id) else {
        return cell;
    };
    ItemCell {
        id: weapon.id,
        rotation: placed.rotation,
        grip: placed.shape().cells().next().unwrap_or((0, 0)),
    }
}

/// What a bag slot's node holds: the slot, drawing itself.
pub(super) fn bag_slot(slot: u8) -> impl Bundle {
    (BagSlotNode(slot), SlotShown::default())
}

/// What dropping something carried on this slot would do: tie it there, if it
/// is an empty bag for a belt (`Inventory::check_tie`), or put it into the
/// holder hung there (`sheathe_aim`).
pub(super) fn tie_aim(carried: &Inventory, held: Held, slot: u8) -> Target {
    if let Some(target) = sheathe_aim(carried, held, slot) {
        return target;
    }
    let allowed = check_place(carried, held.id, slot).is_ok();
    Target::BagSlot { slot, allowed }
}

/// What letting go of a carried belt item on the clothes, away from its slots,
/// would do when it can't be worn: tie it where `belt_place` says, that slot
/// green, or `None` when it can't go on the belt either (red on the clothes,
/// with `belt_refusal`'s words).
pub(super) fn belt_aim(carried: &Inventory, id: Id) -> Option<Target> {
    let slot = belt_place(carried, id).ok()?;
    Some(Target::BagSlot {
        slot,
        allowed: true,
    })
}

/// Something other than a holder let go on a hung place with a holder there:
/// into it, wherever it fits (leatherwork plan PR 2: a held weapon put back,
/// quickly), if it takes it.
fn sheathe_aim(carried: &Inventory, held: Held, place: u8) -> Option<Target> {
    let (hangs, slot) = split_place(place);
    let item = carried.find(held.id)?;
    if !hangs || shared::item::hangs_from_belt(item) {
        return None;
    }
    let holder = carried.tied_in(true).nth(slot as usize)?;
    let inside = Holder::Inside(holder.id);
    let room = carried.first_place_for(held.id, inside, held.rotation);
    Some(Target::Bag {
        bag: holder.id,
        place: room,
        onto: None,
    })
}

/// Why something held can't leave where it is, as far as bag slots go, when
/// letting go there would take it away: a tied bag whose cells are in use, or
/// the belt they are tied to (`Inventory::check_lift`).
pub(super) fn lift_refused(carried: &Inventory, id: Id, aim: Target) -> Option<MoveRefused> {
    let leaving = !matches!(
        aim,
        Target::Nowhere | Target::Body { .. } | Target::BagSlot { .. }
    );
    leaving.then(|| carried.check_lift(id).err()).flatten()
}

/// Shows as many slots as the belt gives, what is tied to each, and green or red
/// on the one something held is over.
pub(super) fn show_bag_slots(
    carried: Res<Carried>,
    holding: Res<Holding>,
    mut slots: Query<(&BagSlotNode, &mut SlotShown)>,
    new_slots: Query<(), Added<BagSlotNode>>,
    mut dom: Dom,
    mut shown_count: Local<Option<(usize, usize)>>,
    empty_icon: Res<EmptyIcon>,
) {
    let inventory = &carried.0;
    let count = inventory.bag_slot_count().min(MOST_SLOTS);
    let hung = inventory.slots_for(true).min(HANG_PLACES);
    // (No slots until the panel is built: then `new_slots`.)
    let changed = *shown_count != Some((count, hung)) || !new_slots.is_empty();
    if changed && !slots.is_empty() {
        *shown_count = Some((count, hung));
        dom.set_flag("clothes/hung", "hidden", hung == 0);
        dom.set_flag("clothes/bags", "hidden", count == 0);
        for row in 0..MOST_SLOTS / 2 {
            dom.set_flag(&format!("clothes/bag_row{row}"), "hidden", row * 2 >= count);
        }
        for slot in 0..MOST_SLOTS {
            dom.set_flag(&format!("clothes/bag{slot}"), "hidden", slot >= count);
        }
    }
    let held = holding.held.map(|held| held.item.id);
    for (&BagSlotNode(place), mut shown) in &mut slots {
        let (hangs, slot) = split_place(place);
        let thing = (inventory.tied_in(hangs).nth(slot as usize))
            .filter(|bag| Some(bag.id) != held)
            .map(|bag| SlotThing {
                item: bag.clone(),
                count: 1,
                faded: false,
                pressable: true,
            });
        let tied = inventory
            .tied_in(hangs)
            .nth(slot as usize)
            .map(|bag| bag.id);
        let aim = match holding.aim {
            Some(Target::BagSlot { slot: at, allowed }) if at == place => Some(allowed),
            // Something held over the holder hung here, to go into it.
            Some(Target::Bag { bag, place, .. }) if hangs && Some(bag) == tied => {
                Some(place.is_some())
            }
            _ => None,
        };
        // (Only when it differs: the slot draws itself again when changed.)
        if shown.thing != thing {
            shown.thing = thing;
        }
        if shown.aim != aim {
            shown.aim = aim;
        }
        let empty = if hangs { &empty_icon.1 } else { &empty_icon.0 };
        let icon = shown.thing.is_none().then(|| empty.clone());
        if shown.icon != icon {
            shown.icon = icon;
            shown.icon_tint = EMPTY_TINT;
        }
    }
}

/// The words for a move refused by the bag slots' rules, and the like.
pub(super) fn explain_move(why: MoveRefused) -> String {
    match why {
        MoveRefused::NotForBelt => {
            "Only a pouch, a bag, a keyring or a lantern goes in a bag slot, and a sheath, scabbard or frog in a weapon's place.".into()
        }
        MoveRefused::HolderTied => "Only one of those can be tied at a time.".into(),
        MoveRefused::TooMany => "It holds no more.".into(),
        MoveRefused::NotTaken => "That doesn't go in there.".into(),
        MoveRefused::NotEmpty => "Only an empty bag can be tied to a belt.".into(),
        MoveRefused::NoSlot => "Your belt has no slot for it.".into(),
        MoveRefused::BagInUse => "Empty the end of your inventory to untie this bag.".into(),
        MoveRefused::StrengthInUse => {
            "Empty the end of your inventory first: you would be weaker, with less room.".into()
        }
        MoveRefused::BeltInUse => "The bags tied to this belt need it.".into(),
        MoveRefused::NoRoom => "There is no room for it.".into(),
        MoveRefused::IntoItself => "It can't go inside itself.".into(),
        MoveRefused::TooBig => "It is too big to go in there.".into(),
        MoveRefused::TooHeavy => "It is too heavy to go in there.".into(),
        MoveRefused::TooDeep => "Too many bags are inside each other already.".into(),
        _ => "It can't go there.".into(),
    }
}

#[cfg(test)]
mod tests;
