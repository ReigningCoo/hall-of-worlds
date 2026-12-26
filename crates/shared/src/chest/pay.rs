//! Coins in a chest spent (companions' home plan PR 3: a kept hireling's
//! retainer taken from its owner's room chest): coins lying in it, not in
//! bags inside it, highest first, the change put back as the fewest coins.
//! Locked ones are never spent, as for coins carried (owner).

use super::Stored;
use crate::id::Id;
use crate::item::{COINS, MadeAt, coin_items};

impl Stored {
    /// What the coins lying in it that may be spent (not locked) are worth in
    /// copper.
    pub fn coins_to_spend(&self) -> u64 {
        (self.items().filter(|item| !item.locked))
            .filter_map(|item| Some(u64::from(item.count()) * item.kind.coin_value()?))
            .sum()
    }

    /// Pays `copper` from the unlocked coins lying in it, gold first, the
    /// change put back: `false`, and nothing changed, if there aren't that many or the
    /// change has no room.
    pub fn pay_coins(
        &mut self,
        copper: u64,
        most: u32,
        made_at: Option<MadeAt>,
        new_id: &mut impl FnMut() -> Id,
    ) -> bool {
        if copper == 0 {
            return true;
        }
        if self.coins_to_spend() < copper {
            return false;
        }
        let mut trial = self.clone();
        let mut taken = 0;
        for kind in COINS.into_iter().rev() {
            let value = kind.coin_value().expect("every one is a coin");
            let stacks: Vec<(Id, u32)> = (trial.items())
                .filter(|item| item.kind == kind && !item.locked)
                .map(|item| (item.id, item.count()))
                .collect();
            for (stack, count) in stacks {
                if taken >= copper {
                    break;
                }
                let needed = (copper - taken).div_ceil(value).min(u64::from(count)) as u32;
                match needed == count {
                    true => drop(trial.take(stack)),
                    false => {
                        let item = (trial.items_mut()).find(|item| item.id == stack);
                        item.expect("found above").count -= needed;
                    }
                }
                taken += u64::from(needed) * value;
            }
        }
        for coins in coin_items(taken - copper, most, made_at, new_id) {
            if trial.put(coins).is_err() {
                return false;
            }
        }
        *self = trial;
        true
    }
}

#[cfg(test)]
mod tests;
