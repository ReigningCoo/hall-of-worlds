//! A run's check, taking only as many bottles of Dye as its bath needs,
//! however many the order names.

use super::{BOTTLE_ML, TailorChecked, TailorJob, TailorRefused, TailoringOrder, Tailorshop};
use crate::id::Id;
use crate::item::{Inventory, Item};
use crate::skill::Skills;

/// Bottles of Dye, one item each, and how many come from each stack.
type DyeTaken = (Vec<Item>, Vec<(Id, u32)>);

/// Only as many bottles as `ml` of dye needs, from the first stacks first.
pub fn bottles_for(dyes: &[(Id, u32)], ml: u32) -> Vec<(Id, u32)> {
    let mut wanted = ml.div_ceil(BOTTLE_ML);
    let mut kept = Vec::new();
    for &(id, count) in dyes {
        if wanted == 0 {
            break;
        }
        let take = count.min(wanted);
        kept.push((id, take));
        wanted -= take;
    }
    kept
}

impl Inventory {
    /// Checks one run of `order` at `shop` for a tailor with `skills`: with
    /// every bottle of Dye it names, then with those its bath needs.
    pub fn check_tailoring(
        &self,
        order: &TailoringOrder,
        shop: &Tailorshop,
        skills: &Skills,
    ) -> Result<TailorChecked, TailorRefused> {
        let checked = self.check_tailoring_row(order, shop, skills)?;
        let ml = match &checked {
            TailorChecked::Process(process) => process.processed.dye_ml,
            TailorChecked::Make(made) => made.uses.dye_ml,
        };
        let needed = bottles_for(checked.dye_stacks(), ml);
        if needed == checked.dye_stacks() {
            return Ok(checked);
        }
        let mut order = order.clone();
        match &mut order.job {
            TailorJob::Process { dyes, .. } | TailorJob::Make { dyes, .. } => *dyes = needed,
        }
        self.check_tailoring_row(&order, shop, skills)
    }

    /// So many bottles from each carried stack named, or all it has left,
    /// one item each, and how many from each. A stack an earlier run emptied
    /// is passed over, unless no stack named is left.
    pub(super) fn tailor_bottles(&self, stacks: &[(Id, u32)]) -> Result<DyeTaken, TailorRefused> {
        let (mut bottles, mut taken) = (Vec::new(), Vec::new());
        for &(id, count) in stacks {
            let Some(stack) = self.carried_piece(id) else {
                continue;
            };
            let count = count.min(stack.count());
            if count == 0 {
                return Err(TailorRefused::NotCarried);
            }
            taken.push((id, count));
            bottles.extend(std::iter::repeat_n(stack.one_off(), count as usize));
        }
        match taken.is_empty() && !stacks.is_empty() {
            true => Err(TailorRefused::NotCarried),
            false => Ok((bottles, taken)),
        }
    }
}
