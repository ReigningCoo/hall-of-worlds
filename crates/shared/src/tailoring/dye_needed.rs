//! A run's check, taking only as many bottles of Dye as its bath needs,
//! however many the order names: of one Dye from the first stacks first, of
//! several in the proportions the order names them.

use super::dye_bath::dye_in;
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

/// As many bottles as `ml` of dye needs of a blend: from the stacks `held`, in
/// the proportions the order `named` them, as near as whole bottles come. Where
/// one runs short the others make it up.
pub(super) fn blended_for(named: &[(Id, u32)], held: &[(Id, u32)], ml: u32) -> Vec<(Id, u32)> {
    let wanted = ml.div_ceil(BOTTLE_ML);
    let share = |id: Id| {
        let named = named.iter().find(|(name, _)| *name == id);
        named.map_or(0, |&(_, count)| u64::from(count))
    };
    let all: u64 = held.iter().map(|&(id, _)| share(id)).sum();
    if all == 0 {
        return bottles_for(held, ml);
    }
    let exact = |id: Id| u64::from(wanted) * share(id);
    let mut kept: Vec<(Id, u32)> = (held.iter())
        .map(|&(id, have)| (id, (exact(id) / all).min(u64::from(have)) as u32))
        .collect();
    // The odd bottles, first to the stacks that lost most to rounding.
    let mut order: Vec<usize> = (0..held.len()).collect();
    order.sort_by_key(|&at| std::cmp::Reverse(exact(held[at].0) % all));
    let most: u32 = held.iter().map(|&(_, have)| have).sum();
    let mut left = wanted.min(most) - kept.iter().map(|&(_, count)| count).sum::<u32>();
    for &at in order.iter().cycle() {
        if left == 0 {
            break;
        }
        if kept[at].1 < held[at].1 {
            kept[at].1 += 1;
            left -= 1;
        }
    }
    kept.retain(|&(_, count)| count > 0);
    kept
}

impl TailoringOrder {
    /// The bottles of Dye it names.
    fn dyes(&self) -> &[(Id, u32)] {
        match &self.job {
            TailorJob::Process { dyes, .. } | TailorJob::Make { dyes, .. } => dyes,
        }
    }
}

impl TailorChecked {
    /// Whether its bottles hold more than one Dye.
    fn blends(&self) -> bool {
        let dyes = match self {
            Self::Process(checked) => &checked.dyes,
            Self::Make(checked) => &checked.dyes,
        };
        let tint = |item: &Item| dye_in(item).map(|(tint, _)| tint);
        dyes.iter().any(|dye| tint(dye) != tint(&dyes[0]))
    }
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
        let needed = match checked.blends() {
            true => blended_for(order.dyes(), checked.dye_stacks(), ml),
            false => bottles_for(checked.dye_stacks(), ml),
        };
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
