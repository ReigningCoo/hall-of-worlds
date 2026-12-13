//! `MobPotion`: a stack of potions a mob carries, as it knows it from its
//! gear (`Mob::regear`), and which of them helps with Health or Mana.

use shared::durability::Condition;
use shared::herb::Stat;
use shared::id::Id;
use shared::item::{Inventory, Quality};
use shared::potion::Contents;

/// One stack of potions carried: its id, how many bottles, what each holds,
/// its quality and condition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MobPotion {
    pub stack: Id,
    pub count: u32,
    pub contents: Contents,
    pub quality: Quality,
    pub condition: Condition,
}

impl MobPotion {
    /// How many steps of `stat` it gives, if it gives some and harms nothing:
    /// a mob drinks no potion with a harmful dose.
    pub(crate) fn helps(&self, stat: Stat) -> Option<i16> {
        let doses = self.contents.doses();
        if doses.iter().any(|dose| dose.step < 0) {
            return None;
        }
        let dose = doses.iter().find(|dose| dose.stat == stat)?;
        Some(dose.step)
    }
}

/// Every stack of potions in `carrying`.
pub(crate) fn potions_of(carrying: &Inventory) -> Vec<MobPotion> {
    (carrying.potion_stacks().into_iter())
        .filter_map(|stack| {
            let top = stack.top();
            Some(MobPotion {
                stack: stack.id,
                count: stack.count(),
                contents: top.bottle()?.contents().clone(),
                quality: top.quality.unwrap_or(Quality::Common),
                condition: top.condition,
            })
        })
        .collect()
}
