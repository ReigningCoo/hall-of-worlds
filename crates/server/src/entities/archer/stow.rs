//! An archer's gear as it swaps (mob combat abilities plan PR 1): what it
//! shoots with put in its pack and its sidearm drawn (from a holder hung at
//! its belt quickly, `energy::drawing_cost`; from its pack as slowly as
//! putting it on), and back again, the sidearm sheathed if it has a holder
//! for it. What is too long for its pack is dropped at its feet instead
//! (Claude's default, as nothing but a shield can be slung on the back yet),
//! and only once it has nothing left to shoot (`Sidearm::drops`). Each works
//! on a copy and changes nothing when it can't be done.

use shared::id::Id;
use shared::item::{Holder, Inventory, Item, Placed, Rotation, StackLimits};
use shared::ranged::HeldLauncher;

/// Something carried (not worn) that shoots ammunition: what an archer with
/// its sidearm drawn put away.
pub(super) fn carried_launcher(carrying: &Inventory) -> Option<&Item> {
    carried(carrying).find(|item| HeldLauncher::of(item).is_some_and(|held| held.shoots()))
}

/// An archer's sidearm, and drawing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Sidearm {
    pub weapon: Id,
    /// What drawing it costs.
    pub cost: u32,
    /// What it shoots with doesn't fit its pack, so would be dropped.
    pub drops: bool,
}

/// The weapon it would draw instead of `launcher`, and what drawing it costs:
/// one sheathed at its belt first, else the first in its pack.
pub(super) fn sidearm_draw(carrying: &Inventory, launcher: Id) -> Option<Sidearm> {
    let weapons = carried(carrying).filter(|item| is_sidearm(item));
    let weapons: Vec<Id> = weapons.map(|item| item.id).collect();
    let first = weapons.iter().find(|&&id| carrying.is_sheathed(id));
    let sidearm = *first.or(weapons.first())?;
    let (cost, dropped) = draw(&mut carrying.clone(), launcher, sidearm)?;
    Some(Sidearm {
        weapon: sidearm,
        cost,
        drops: dropped.is_some(),
    })
}

/// Puts `launcher` in the pack (or, too long for it, lets go of it) and draws
/// `sidearm` into a hand: what it cost, and what was let go of.
pub(super) fn draw(
    carrying: &mut Inventory,
    launcher: Id,
    sidearm: Id,
) -> Option<(u32, Option<Item>)> {
    let mut after = carrying.clone();
    let (mut cost, dropped) = match put_away(&mut after, launcher) {
        Some(cost) => (cost, None),
        None => (0, Some(after.hand_over(launcher)?)),
    };
    cost += after
        .wear_swapping(sidearm, false, StackLimits::NONE)
        .ok()?
        .cost;
    *carrying = after;
    Some((cost, dropped))
}

/// Puts away the weapons held (into a holder hung for each, else the pack)
/// and takes `launcher` back into its hands: what it cost.
pub(super) fn swap_back(carrying: &mut Inventory, launcher: Id) -> Option<u32> {
    let mut after = carrying.clone();
    let mut cost = 0;
    let held = (after.worn.iter()).filter(|item| item.is_held() && is_sidearm(item));
    let held: Vec<Id> = held.map(|item| item.id).collect();
    for weapon in held {
        cost += match after.sheath_for_held(weapon) {
            Some(holder) => after.sheathe(weapon, holder).ok()?,
            None => put_away(&mut after, weapon)?,
        };
    }
    cost += after
        .wear_swapping(launcher, false, StackLimits::NONE)
        .ok()?
        .cost;
    *carrying = after;
    Some(cost)
}

/// A weapon for hand to hand: a blade or a blunt weapon.
fn is_sidearm(item: &Item) -> bool {
    item.kind.blade_family().is_some() || item.kind.blunt_family().is_some()
}

/// Puts this worn item in the pack wherever it fits, either way round: what
/// it cost.
fn put_away(carrying: &mut Inventory, id: Id) -> Option<u32> {
    let to = Holder::Inventory;
    let (x, y, rotation) = [Rotation::None, Rotation::Quarter]
        .into_iter()
        .find_map(|turned| carrying.first_place_for(id, to, turned))?;
    let cost = carrying.move_cost(id, to);
    carrying.move_item(id, to, x, y, rotation).ok()?;
    Some(cost)
}

/// Everything carried, in bags and holders too, but not what is worn.
fn carried(carrying: &Inventory) -> impl Iterator<Item = &Item> {
    fn inside(placed: &[Placed]) -> Vec<&Item> {
        let each = placed.iter().map(|placed| &placed.item);
        each.flat_map(|item| std::iter::once(item).chain(inside(&item.contents)))
            .collect()
    }
    let tied = carrying
        .bag_slots
        .iter()
        .flat_map(|bag| inside(&bag.contents));
    inside(&carrying.items).into_iter().chain(tied)
}
