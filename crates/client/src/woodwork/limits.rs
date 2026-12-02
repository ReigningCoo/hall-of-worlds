//! What each input box takes: any step's boxes take a log or a piece of wood
//! stock (carried, or lying in reach: logs are heavy) and a bottle of oil or
//! a potion as the finish, carried; at most `MOST_WOOD` pieces a step and
//! one finish on the whole row. Which piece fits where is the rules' to say
//! (`Inventory::check_woodwork`), shown beside the steps.

use shared::craft::Quench;
use shared::id::Id;
use shared::item::{Inventory, Item};
use shared::woodwork::wood_of;

use super::bench::{Bench, Kind, Station};
use super::here::ShopNow;
use crate::craft_panel::Refusal;

/// The most pieces of wood a step's boxes take (a product joins at most
/// two parts now; room for one more).
pub(super) const MOST_WOOD: usize = 3;

/// What a box takes, and how to empty or move a filled one.
pub(super) fn tip(filled: bool) -> String {
    let takes = "A log or a piece of wood (a plank, stave, billet or shaft), carried or \
        lying in reach; or a bottle of oil or a potion to finish it";
    match filled {
        true => format!("{takes}. Click to take it out, or drag it to another box."),
        false => format!("{takes}."),
    }
}

/// The log, piece or bottle `id`: carried (not in the bin), else lying in
/// reach.
pub(super) fn to_hand<'a>(carried: &'a Inventory, shop: &'a ShopNow, id: Id) -> Option<&'a Item> {
    carried.carried_piece(id).or_else(|| shop.lying(id))
}

/// What `id` counts as in a box, or why it can't go in one.
pub(super) fn kind_of(carried: &Inventory, shop: &ShopNow, id: Id) -> Result<Kind, Refusal> {
    if carried.is_worn(id) {
        return Err("Take it off first");
    }
    let item = to_hand(carried, shop, id).ok_or("Not carried nor in reach")?;
    if wood_of(item).is_some() {
        return Ok(Kind::Wood);
    }
    match Quench::of(item) {
        Some(Quench::Oil | Quench::Potion(_)) if carried.carried_piece(id).is_some() => {
            Ok(Kind::Finish)
        }
        Some(Quench::Oil | Quench::Potion(_)) => Err("Pick the bottle up first"),
        Some(Quench::Water | Quench::Brine) => Err("Only oil or a potion finishes wood"),
        None => Err("Only logs, wood, and oil or a potion to finish"),
    }
}

/// Whether a step keeps to its limit of wood, and a piece is never in two
/// boxes of it.
pub(super) fn station_ok(station: &Station) -> Result<(), Refusal> {
    if station.inputs.of(Kind::Wood).count() > MOST_WOOD {
        return Err("No room for more wood in this step");
    }
    let ids = || station.inputs.0.iter().map(|input| input.id);
    if ids()
        .enumerate()
        .any(|(at, id)| ids().take(at).any(|o| o == id))
    {
        return Err("Already in this step");
    }
    Ok(())
}

/// Whether the whole row keeps to one finish, and a piece in one box.
pub(super) fn bench_ok(steps: &[Station]) -> Result<(), Refusal> {
    let mut seen: Vec<Id> = Vec::new();
    let mut finishes = 0;
    for station in steps {
        station_ok(station)?;
        for input in &station.inputs.0 {
            if seen.contains(&input.id) {
                return Err("Already in another box");
            }
            seen.push(input.id);
            finishes += usize::from(input.kind == Kind::Finish);
        }
    }
    match finishes > 1 {
        true => Err("Only one finish"),
        false => Ok(()),
    }
}

/// Whether a step shows an empty box for more.
pub(super) fn has_room(bench: &Bench, station: &Station) -> bool {
    let wood = station.inputs.of(Kind::Wood).count();
    let finish = bench.all(Kind::Finish).is_empty();
    wood < MOST_WOOD || finish
}
