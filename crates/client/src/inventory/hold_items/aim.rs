//! What letting go of what is held, where it is, would do.

use bevy::prelude::*;
use shared::bonus::{may_use_on_self, usable_on_self};
use shared::item::StackLimits;

use super::super::bag_slots::tie_aim;
use super::super::hold::{Held, Target};
use super::super::wear_note::try_wearing;
use super::super::{Carried, Holding};
use super::{Under, worth_wearing};
use crate::common::{GROUND, GameView, HeldGift, HeldOverGifts, HeldOverText};
use crate::dom::HeldOver;
use crate::widgets::CELL;

/// What letting go of `held` at `at`, over this, would do. Says too whose
/// grid of stock it is over, and what text it would be written into.
pub(super) fn aim_at(
    held: Held,
    (at, over): (Option<Vec2>, HeldOver),
    holding: &Holding,
    carried: &Carried,
    under: &Under,
    view: &State<GameView>,
    (over_gifts, over_text): (&mut ResMut<HeldOverGifts>, &mut ResMut<HeldOverText>),
) -> Target {
    let Under {
        grids,
        marks,
        parents,
        stacks,
        god,
        sheet,
        trading,
        slots,
        their,
    } = under;
    let inventory = &carried.0;
    let from_stock = holding.stock.as_ref().map(|(with, _)| *with);
    // One of our grids, and the cell of it the pointer is in.
    let cell = over.cell.and_then(|(grid, x, y)| {
        let owner = grids.get(grid).ok()?;
        Some((owner.holder, x, y))
    });
    // Only what is in front counts: the bin destroys things.
    // The thing in front, or the nearest thing it is in, that is somewhere to
    // let go: markup nests what it shows (a row's words are in the row).
    let front = over.front.and_then(|front| {
        let up = std::iter::once(front).chain(parents.iter_ancestors(front));
        up.filter_map(|entity| marks.get(entity).ok()).find(
            |(bin, drop, body, gifts, text, slot, given)| {
                let other = gifts.is_some() || text.is_some() || slot.is_some();
                *bin || *drop || *body || other || given.is_some()
            },
        )
    });
    let on_slot = front.and_then(|marks| marks.5).map(|slot| slot.0);
    let on_given = front.and_then(|marks| marks.6).copied();
    let (on_bin, on_drop, on_body, on_gifts, on_text) = front
        .map(|(is_bin, is_drop, is_body, gifts, text, _, _)| {
            (
                is_bin,
                is_drop,
                is_body,
                gifts.map(|gifts| gifts.0),
                text.map(|text| text.0),
            )
        })
        .unwrap_or_default();
    let on_row = on_gifts;
    // The Back row slings a shield there (shields plan PR 6).
    let wear_at = super::slot_at(over.front, parents, slots);
    // Something of theirs can only go back to them (a shop's stock to the
    // Buying box too, and back); something carried not to a shop's.
    // A companion's grids go by their own rules (`theirs`).
    let on_gifts = on_gifts.filter(|&to| match super::theirs::may_go(their, from_stock, to) {
        Some(may) => may,
        None => match from_stock {
            Some(from) => super::trade::may_go_to(trading, held.id, (from, to)),
            None => !super::trade::is_shops(trading, to),
        },
    });
    over_gifts.0 = on_gifts.zip(at).map(|(to, at)| HeldGift {
        to,
        item: held.id,
        rotation: held.rotation,
        corner: at - (Vec2::new(held.grip.0 as f32, held.grip.1 as f32) + 0.5) * CELL,
    });
    // Written into the box: the item itself stays where it was.
    over_text.set_if_neq(HeldOverText(on_text));
    if on_text.is_some() {
        return Target::Nowhere;
    }
    if let Some(given) = on_given {
        // Given to one of the player's own companions (`given`).
        return super::given::given_aim(&carried.0, holding, held.id, given);
    }
    if let Some(slot) = on_slot {
        // Only a whole bag that is carried can be tied.
        let whole = holding.stock.is_none() && holding.group.is_none();
        if !whole || holding.counted.is_some() {
            return Target::BagSlot {
                slot,
                allowed: false,
            };
        }
        return tie_aim(&carried.0, held, slot);
    }
    if let Some((with, item)) = &holding.stock {
        let from_ground = *with == GROUND;
        if on_drop {
            // On the ground already, or someone else's.
            return Target::Drop { allowed: false };
        }
        if from_ground && on_bin {
            return Target::Bin;
        }
        if from_ground && on_body && super::read::is_scroll(item) {
            // One scroll is read into its book (`read`).
            let allowed = super::read::readable(&sheet.0, item);
            return Target::Body {
                allowed,
                at: wear_at,
            };
        }
        if from_ground && on_body && usable_on_self(item.top()) {
            // Its top one is eaten (`eat`), unless refused to the player's kind.
            let allowed = may_use_on_self(item.top(), carried.0.creature);
            return Target::Body {
                allowed,
                at: wear_at,
            };
        }
        if from_ground && on_body {
            // Only the top of a stack goes on.
            let tried = try_wearing(&carried.0, (held.id, Some(item)), wear_at, god.0, stacks.0);
            return Target::Body {
                allowed: worth_wearing(tried),
                at: wear_at,
            };
        }
        // A shop's goes only into the Buying box, never the inventory.
        let shops = super::trade::is_shops(trading, *with);
        if on_bin || on_body || on_row.is_some() || shops {
            return Target::Nowhere;
        }
        // Only what is on the ground can go on a stack, not someone's stock.
        let limits = if from_ground {
            stacks.0
        } else {
            StackLimits::NONE
        };
        let target = super::super::hold::target_for_new(inventory, item, held, cell, limits);
        return target;
    }
    if on_drop {
        // Only sites have ground.
        return Target::Drop {
            allowed: *view.get() == GameView::Dungeon,
        };
    }
    if on_bin {
        // In it already: nothing happens.
        return match carried.0.in_bin(held.id) {
            true => Target::Nowhere,
            false => Target::Bin,
        };
    }
    if let Some(someone) = on_row {
        return Target::Someone(someone);
    }
    if on_body {
        // On it already: nothing happens, whatever it is over, unless a
        // shield goes between the hand and the back.
        let moves = (carried.0.worn.iter()).any(|worn| worn.id == held.id && wear_at.moves(worn));
        if carried.0.is_worn(held.id) && !moves {
            return Target::Nowhere;
        }
        if let Some((_, scroll)) = super::read::held_scroll(&carried.0, holding, held.id) {
            // One scroll is read into its book (`read`).
            let allowed = super::read::readable(&sheet.0, &scroll);
            return Target::Body {
                allowed,
                at: wear_at,
            };
        }
        if let Some(stack) = super::eat::carried_food(&carried.0, holding, held.id) {
            // Its top one is eaten (`eat`), unless refused to the player's kind.
            let top = carried.0.find(stack).map(|item| item.top());
            let allowed = top.is_some_and(|top| may_use_on_self(top, carried.0.creature));
            return Target::Body {
                allowed,
                at: wear_at,
            };
        }
        // What is in its way comes off (owner, 2026-11-07).
        let tried = try_wearing(&carried.0, (held.id, None), wear_at, god.0, stacks.0);
        // A belt item that can't be worn ties to the belt where there is room
        // (owner, 2026-12-21), whole things only.
        let whole = holding.group.is_none() && holding.counted.is_none();
        if !worth_wearing(tried)
            && whole
            && let Some(tie) = super::super::bag_slots::belt_aim(&carried.0, held.id)
        {
            return tie;
        }
        return Target::Body {
            allowed: worth_wearing(tried),
            at: wear_at,
        };
    }
    super::super::hold::target(inventory, held, cell, stacks.0)
}
