//! When things were put down, for all of an item's clocks together: moving
//! those times on, so what lay in a Saved Area's file didn't age there
//! (`saved_area::SavedArea::move_on_to`).

use super::Item;
use crate::item_form::ItemForm;

impl Item {
    /// Everything in it that is lying (itself, those stacked on it, those
    /// inside) was put down `secs` later than it says: decay, yeast, resting
    /// food, casks and glass. What isn't lying stays so.
    pub(crate) fn lay_down_later(&mut self, secs: u64) {
        let of_form = match &mut self.form {
            Some(ItemForm::Yeast(yeast)) => Some(&mut yeast.lying_since),
            Some(ItemForm::Food(food)) => food.rest.as_mut().map(|rest| &mut rest.lying_since),
            Some(ItemForm::Cask(cask)) => Some(&mut cask.time.lying_since),
            Some(ItemForm::Bottle(bottle)) => Some(&mut bottle.glass.lying_since),
            Some(ItemForm::Vessel(vessel)) => Some(&mut vessel.glass.lying_since),
            _ => None,
        };
        let decay = &mut self.decay.lying_since;
        for since in of_form.into_iter().chain([decay]).flatten() {
            *since = since.saturating_add(secs);
        }
        let inside = self.contents.iter_mut().map(|placed| &mut placed.item);
        for item in self.above.iter_mut().chain(inside) {
            item.lay_down_later(secs);
        }
    }
}
