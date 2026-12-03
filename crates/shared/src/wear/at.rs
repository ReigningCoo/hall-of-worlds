//! Where something goes on: as usual, or a shield slung on the back (shields
//! plan PR 6). The client says which by the row it is let go on; the shield's
//! form keeps it (`ShieldForm::slung`) for every rule after.

use serde::{Deserialize, Serialize};

use crate::energy::{drawing_cost, dressing_cost};
use crate::id::Id;
use crate::item::{Inventory, Item, StackLimits};
use crate::item_form::ItemForm;
use crate::wear::{Swapped, WearRefused};

/// Where a player puts something on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WearAt {
    /// Where its kind is worn: a shield in a hand.
    #[default]
    Usual,
    /// A round, kite or tower shield slung on the back; anything else as usual.
    Back,
}

impl WearAt {
    /// Makes `item` go on here: a shield's form is told where. Refused for a
    /// buckler on the back.
    pub fn set_on(self, item: &mut Item) -> Result<(), WearRefused> {
        let Some(ItemForm::Shield(shield)) = &mut item.form else {
            return Ok(());
        };
        let back = self == WearAt::Back;
        if back && !shield.slings() {
            return Err(WearRefused::NotOnBack);
        }
        shield.slung = back;
        Ok(())
    }

    /// Whether a worn `item` is somewhere else than here, so putting it on
    /// here moves it: a shield from the hand to the back, or back.
    pub fn moves(self, item: &Item) -> bool {
        matches!(item.form, Some(ItemForm::Shield(_))) && item.is_slung() != (self == WearAt::Back)
    }
}

impl Inventory {
    /// `wear_swapping` (only the top of a stack), put on `at`: a worn shield
    /// moved between the hand and the back, the rest as usual. A weapon drawn
    /// from a holder hung at the belt takes `drawing_cost` for itself.
    pub fn wear_swapping_at(
        &mut self,
        id: Id,
        at: WearAt,
        god: bool,
        limits: StackLimits,
    ) -> Result<Swapped, WearRefused> {
        let mut after = self.clone();
        let sheathed = self.is_sheathed(id);
        let worn = (after.worn.iter()).position(|item| item.id == id);
        let mut item = match worn {
            Some(place) if at.moves(&after.worn[place]) => after.worn.remove(place),
            Some(_) => return Err(WearRefused::AlreadyWorn),
            None => after.take_top(id).ok_or(WearRefused::NoSuchItem)?,
        };
        at.set_on(&mut item)?;
        let grams = item.total_weight();
        let mut swapped = after.swap_in(item, god, limits)?;
        if sheathed {
            let quicker = dressing_cost(grams) - drawing_cost(grams);
            swapped.cost = swapped.cost.saturating_sub(quicker);
        }
        *self = after;
        Ok(swapped)
    }

    /// `wear_new_swapping`, put on `at`.
    pub fn wear_new_swapping_at(
        &mut self,
        mut item: Item,
        at: WearAt,
        god: bool,
        limits: StackLimits,
    ) -> Result<Swapped, WearRefused> {
        at.set_on(&mut item)?;
        let mut after = self.clone();
        let swapped = after.swap_in(item, god, limits)?;
        *self = after;
        Ok(swapped)
    }
}
