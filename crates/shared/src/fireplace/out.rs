//! Putting a fireplace's fire out by hand (FAB menu plan PR 4): as a
//! campfire's (`Campfire::extinguish`), its unburnt kindling back into its
//! log basket. Burning leaves no Ash here, so neither does putting it out.

use super::{Fireside, KINDLING_PER_PLACE};
use crate::id::Id;
use crate::item::Item;
use crate::material::Material;
use crate::woodcutting::new_kindling;

impl Fireside {
    /// Puts its fire out at `now`, its unburnt kindling into the basket
    /// (onto a stack of the same wood with room, else a free place): what
    /// didn't fit, new items with ids from `new_id`. `None` if it isn't
    /// burning kindling (unlit, or always lit).
    pub fn extinguish(&mut self, now: u64, new_id: &mut impl FnMut() -> Id) -> Option<Vec<Item>> {
        if self.always_lit {
            return None;
        }
        let out = self.fire.as_ref()?.extinguish(now)?;
        self.fire = None;
        let mut left = Vec::new();
        for (wood, count) in out.kindling {
            let over = self.basket_up(wood, count, new_id);
            if over > 0 {
                left.push(new_kindling(wood, over, new_id(), None));
            }
        }
        Some(left)
    }

    /// Puts `count` pieces of `wood`'s kindling in the basket: how many
    /// didn't fit.
    fn basket_up(
        &mut self,
        wood: Material,
        mut count: u32,
        new_id: &mut impl FnMut() -> Id,
    ) -> u32 {
        let most = KINDLING_PER_PLACE;
        for place in self.basket.iter_mut() {
            if count == 0 {
                break;
            }
            match place {
                Some(item) if item.kindling().is_some_and(|k| k.wood == wood) => {
                    let room = most.saturating_sub(item.count());
                    let added = room.min(count);
                    item.count += added;
                    count -= added;
                }
                Some(_) => {}
                None => {
                    let added = most.min(count);
                    *place = Some(new_kindling(wood, added, new_id(), None));
                    count -= added;
                }
            }
        }
        count
    }
}
