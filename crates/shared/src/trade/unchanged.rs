//! Whether something offered is still as it was last shown to the other side
//! of a trade: what locking in goes by. Time passing isn't a change (clocks,
//! a lantern burning, wear under a whole percent); anything taken out, used,
//! poured or put in is.

use crate::durability::Condition;
use crate::item::Item;
use crate::item_form::ItemForm;

/// How many millilitres a lantern burns before it counts as changed.
const BURNT_ML: u32 = 10;

/// Whether `now` is `then` as far as whoever is offered it is concerned: the
/// same things, as many, holding the same.
pub fn unchanged(then: &Item, now: &Item) -> bool {
    then.id == now.id
        && then.count == now.count
        && then.above.len() == now.above.len()
        && then.contents.len() == now.contents.len()
        && then.own_weight_as_shown() == now.own_weight_as_shown()
        && as_offered(then) == as_offered(now)
        && (then.above.iter().zip(&now.above)).all(|(then, now)| unchanged(then, now))
        // Moving things about inside a bag changes nothing.
        && then.contents.iter().all(|inside| {
            (now.contents.iter())
                .find(|other| other.item.id == inside.item.id)
                .is_some_and(|other| unchanged(&inside.item, &other.item))
        })
}

impl Item {
    /// What it weighs alone, a lantern's oil left out (it burns).
    fn own_weight_as_shown(&self) -> u32 {
        match self.form {
            Some(ItemForm::Lantern(_)) => 0,
            _ => self.own_weight(),
        }
    }
}

/// The item alone, without what time changes.
fn as_offered(item: &Item) -> Item {
    let mut copy = item.as_compared();
    copy.contents.clear();
    copy.condition = Condition {
        now: item.condition.now / 100,
        ceiling: item.condition.ceiling / 100,
    };
    match &mut copy.form {
        Some(ItemForm::Cask(cask)) => *cask.time = Default::default(),
        Some(ItemForm::Lantern(lantern)) => {
            lantern.ml /= BURNT_ML;
            lantern.burnt = 0;
        }
        Some(ItemForm::Food(food)) => {
            if let Some(rest) = &mut food.rest {
                rest.rested = 0;
                rest.lying_since = None;
            }
        }
        _ => {}
    }
    copy
}
