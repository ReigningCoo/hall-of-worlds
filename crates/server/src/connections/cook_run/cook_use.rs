//! What one run of a cooking process takes (`cook.rs`), once checked: each
//! source whole (carried, or from the hearth's storage), each food stack's
//! count, butchered pieces by the gram with the rest of one left, whole
//! bottles given back empty, vessels and casks drawn from.

use std::collections::BTreeMap;

use shared::cooking::{CookOrder, OrderInput, cut_down, cuts, drawn};
use shared::id::Id;
use shared::item::{Item, ItemKind};
use shared::pour::BOTTLE_ML;

use super::cook_kitchen::KitchenHere;
use crate::ServerWorld;
use crate::connections::hands::{Hands, change_one};
use crate::ids::new_id;
use crate::sites::{bench_tools, keep_bench};

/// Whether anything `order` uses is The Way Inn's own (`item::OfInn`), and so
/// what it makes: its food and drink, not the hearth and tools.
pub(super) fn uses_inns(hands: &impl Hands, order: &CookOrder, here: &KitchenHere) -> bool {
    let inputs =
        (order.steps.iter().flat_map(|step| &step.inputs)).filter_map(|input| match input {
            OrderInput::Food { stack, .. }
            | OrderInput::Liquid { stack, .. }
            | OrderInput::Weighed { stack, .. } => Some(*stack),
            OrderInput::WaterFaced { .. } => None,
        });
    let sources = order.sources.iter().flatten().copied();
    inputs.chain(sources).chain(order.culture).any(|id| {
        let carried = hands.inventory().find(id);
        let found = carried.or_else(|| here.storage.iter().find(|item| item.id == id));
        found.is_some_and(Item::makes_inns)
    })
}

/// Takes what one run of `order` uses at `here`.
pub(super) fn use_up(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    order: &CookOrder,
    here: &KitchenHere,
) {
    for &source in order.sources.iter().flatten() {
        if hands
            .inventory_mut()
            .take_one(source, &mut new_id)
            .is_some()
        {
            continue;
        }
        if let Some((key, craft)) = here.bench {
            let mut tools = bench_tools(world, key, craft);
            if tools.take(source).is_some() {
                keep_bench(world, key, tools);
            }
        }
    }
    let mut liquids: BTreeMap<Id, u32> = BTreeMap::new();
    let mut weighed: BTreeMap<Id, u32> = BTreeMap::new();
    for input in order.steps.iter().flat_map(|step| &step.inputs) {
        match *input {
            OrderInput::Food { stack, count } => {
                // All at once: how many comes from the client's order.
                let carried = hands.inventory_mut();
                if let Some(used) = carried.lift_count(stack, count, &mut new_id) {
                    carried.hand_over(used);
                }
            }
            OrderInput::Liquid { stack, ml } => {
                let drawn = liquids.entry(stack).or_default();
                *drawn = drawn.saturating_add(ml);
            }
            OrderInput::Weighed { stack, grams } => {
                let taken = weighed.entry(stack).or_default();
                *taken = taken.saturating_add(grams);
            }
            OrderInput::WaterFaced { .. } => {}
        }
    }
    // All of a stack's at once: its top one is what was checked for it all.
    for (stack, ml) in liquids {
        draw(hands, world, stack, ml);
    }
    for (stack, grams) in weighed {
        cut(hands, world, stack, grams);
    }
}

/// Takes `grams` from the carried stack `stack` of butchered pieces, from its
/// top one down: whole ones used up, the last left lighter.
fn cut(hands: &mut impl Hands, world: &mut ServerWorld, stack: Id, grams: u32) {
    let Some(item) = hands.inventory().find(stack) else {
        return;
    };
    let (mut whole, mut part) = (0, 0);
    for (piece, taken) in cuts(item, 0, grams) {
        match taken == piece.own_weight() {
            true => whole += 1,
            false => part = taken,
        }
    }
    let carried = hands.inventory_mut();
    if let Some(used) = carried.lift_count(stack, whole, &mut new_id) {
        carried.hand_over(used);
    }
    if part > 0 {
        change_one(hands, world, stack, |piece| cut_down(piece, part));
    }
}

/// Draws `ml` from the carried container stack `stack`: whole bottles taken
/// and given back empty, a vessel (a stack's top one) or cask left holding
/// less.
fn draw(hands: &mut impl Hands, world: &mut ServerWorld, stack: Id, ml: u32) {
    let Some(item) = hands.inventory().find(stack) else {
        return;
    };
    if item.top().kind == ItemKind::Bottle {
        for _ in 0..ml / BOTTLE_ML {
            if let Some(bottle) = hands.inventory_mut().take_one(stack, &mut new_id) {
                hands.give(world, drawn(&bottle, BOTTLE_ML));
            }
        }
        return;
    }
    change_one(hands, world, stack, |one| drawn(one, ml));
}
