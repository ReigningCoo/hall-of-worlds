//! Worn bags slowing what goes in and out (durability plan PR 4): a move
//! into or out of a bag takes a short time ÷ the bag's effectiveness, at
//! most four times as long. Bags worn (on the back, tied at the belt) count
//! together, at their average; a bag lying loose in the inventory counts on
//! its own. A broken bag still opens, at the slowest.

use super::{FULL, Wears, effectiveness, wears};
use crate::energy::bag_cost;
use crate::id::Id;
use crate::item::{Holder, Inventory, Item};

/// The most a worn bag slows moves, in percent: four times as long.
pub const MOST_SLOWED: u32 = 400;

/// How long a move into or out of a bag working at `effectiveness` takes,
/// in percent of a perfect one's.
pub fn slowed_percent(effectiveness: u16) -> u32 {
    match effectiveness {
        0 => MOST_SLOWED,
        working => (100 * u32::from(FULL) / u32::from(working)).min(MOST_SLOWED),
    }
}

impl Inventory {
    /// The bags worn: on the body and tied at the belt.
    fn worn_bags(&self) -> impl Iterator<Item = &Item> {
        (self.worn.iter().chain(&self.bag_slots))
            .filter(|item| wears(item.kind) == Some(Wears::Bag))
    }

    /// How long moving in or out of `bag` takes, in percent of a perfect
    /// bag's: the worn bags' average effectiveness if it is worn, else its
    /// own.
    pub fn bag_percent(&self, bag: Id) -> u32 {
        let worn = self.worn_bags().any(|item| item.id == bag);
        let working = match worn {
            true => {
                let all: Vec<u32> = (self.worn_bags())
                    .map(|item| u32::from(effectiveness(item.condition.now)))
                    .collect();
                (all.iter().sum::<u32>() / all.len().max(1) as u32) as u16
            }
            false => self
                .find(bag)
                .map_or(FULL, |item| effectiveness(item.condition.now)),
        };
        slowed_percent(working)
    }

    /// What moving the carried item `id` to `to` costs for the bags it goes
    /// out of and into (`energy::bag_cost`): nothing within one grid.
    pub fn bag_move_cost(&self, id: Id, to: Holder) -> u32 {
        let from = self.placed(id).map(|(from, _)| from);
        if from == Some(to) {
            return 0;
        }
        [from, Some(to)]
            .into_iter()
            .flatten()
            .filter_map(|holder| match holder {
                Holder::Inside(bag) => Some(bag_cost(self.bag_percent(bag))),
                Holder::Inventory => None,
            })
            .sum()
    }
}
