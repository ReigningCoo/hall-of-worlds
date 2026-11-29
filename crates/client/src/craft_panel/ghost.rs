//! Ghosts (moved from `cooking` for the Codex, crafting panels plan PR 4):
//! what something loaded onto a panel (a recipe's Make) asks of a step and
//! is not put in yet, drawn among the step's boxes as the kind's stand-in
//! item, faint, framed red unless something held is aimed at it. Each
//! wanted input takes, in order, from the boxes holding what matches it.

use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Inventory, Item};

use super::picture::space_shown;
use crate::dom::SlotShown;

/// Something a step wants: how much, and which items give it.
pub trait Wants {
    /// How much is wanted (items, or millilitres).
    fn amount(&self) -> u32;
    /// Whether `item` gives it.
    fn takes(&self, item: &Item) -> bool;
}

/// One ghost: which of the step's wanted inputs, and how much of it is
/// still missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ghost {
    pub input: usize,
    pub missing: u32,
}

/// What of `wanted` the step's boxes (`put`: stacks with amounts) don't
/// give: `given` first takes what comes from elsewhere (the water faced),
/// as much as it has of what is asked, returning what it gave.
pub fn ghosts<W: Wants>(
    wanted: &[W],
    put: &[(Id, u32)],
    carried: &Inventory,
    mut given: impl FnMut(&W, u32) -> u32,
) -> Vec<Ghost> {
    let mut left: Vec<(Id, u32)> = put.to_vec();
    let mut ghosts = Vec::new();
    for (input, wants) in wanted.iter().enumerate() {
        let mut need = wants.amount();
        need -= given(wants, need).min(need);
        for (id, has) in left.iter_mut() {
            let fits = (carried.find(*id)).is_some_and(|stack| wants.takes(stack.top()));
            if need > 0 && fits {
                let taken = need.min(*has);
                (need, *has) = (need - taken, *has - taken);
            }
        }
        if need > 0 {
            ghosts.push(Ghost {
                input,
                missing: need,
            });
        }
    }
    ghosts
}

/// A ghost's look: `stand_in` (the kind's usual item) faint with `count`,
/// framed red unless `aimed` says otherwise; its tip is `words` with how
/// to fill it or give up on it.
pub fn ghost_shown(
    (stand_in, count): (Option<&Item>, u32),
    icon: Handle<Image>,
    aimed: Option<bool>,
    (words, without): (&str, &str),
) -> (SlotShown, String) {
    let stack = stand_in.map(|item| (item, count.max(1)));
    let mut shown = space_shown(stack, icon, aimed.or(Some(false)));
    if let Some(thing) = &mut shown.thing {
        thing.faded = true;
    }
    let tip = format!("Missing {words}: drop one here, or click or tap to {without}");
    (shown, tip)
}
