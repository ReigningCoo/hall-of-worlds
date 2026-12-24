//! Salting (durability plan PR 2): Salt held over a carried cut of meat or a
//! raw hide salts it, using Salt by its weight (`food::SALTED_PERCENT`, at
//! `alchemy::SALT_GRAMS` each). Salted meat keeps ten times as long; a
//! salted hide stops rotting until it is tanned.

use super::saltable;
use crate::alchemy::SALT_GRAMS;
use crate::food::SALTED_PERCENT;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind};

/// Why salting was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaltRefused {
    /// Either isn't carried.
    NotCarried,
    /// The first isn't Salt.
    NotSalt,
    /// The second isn't meat or a raw hide, or is salted already.
    NotSaltable,
    /// Not enough Salt in the stack.
    TooLittle { needs: u32 },
}

impl SaltRefused {
    pub fn words(self) -> String {
        match self {
            Self::NotCarried => "it isn't carried".to_owned(),
            Self::NotSalt => "that isn't salt".to_owned(),
            Self::NotSaltable => "only unsalted meat and hides can be salted".to_owned(),
            Self::TooLittle { needs } => format!("it needs {needs} salt"),
        }
    }
}

/// How much Salt salting the stack `item` takes: its weight ×
/// `SALTED_PERCENT`, in whole Salt, at least one.
pub fn salt_needed(item: &Item) -> u32 {
    (item.total_weight() * SALTED_PERCENT)
        .div_ceil(100 * SALT_GRAMS)
        .max(1)
}

impl Inventory {
    /// Whether the carried Salt stack `salt` may salt the carried `target`:
    /// how much it would use.
    pub fn check_salt(&self, salt: Id, target: Id) -> Result<u32, SaltRefused> {
        let (Some(salt), Some(target)) = (self.carried_piece(salt), self.carried_piece(target))
        else {
            return Err(SaltRefused::NotCarried);
        };
        if salt.top().kind != ItemKind::Salt {
            return Err(SaltRefused::NotSalt);
        }
        if !target.members().all(saltable) || self.is_worn(target.id) {
            return Err(SaltRefused::NotSaltable);
        }
        let needs = salt_needed(target);
        match salt.count() >= needs {
            true => Ok(needs),
            false => Err(SaltRefused::TooLittle { needs }),
        }
    }

    /// Salts `target` with Salt from `salt`, using what `check_salt` says.
    /// Part of a Salt stack lifted off takes its id from `new_id`.
    pub fn salt(
        &mut self,
        salt: Id,
        target: Id,
        new_id: &mut impl FnMut() -> Id,
    ) -> Result<u32, SaltRefused> {
        let needs = self.check_salt(salt, target)?;
        let Some(stack) = self.find_mut(target) else {
            return Err(SaltRefused::NotCarried);
        };
        stack.decay.salted = true;
        for member in &mut stack.above {
            member.decay.salted = true;
        }
        let used = self.lift_count(salt, needs, new_id);
        used.and_then(|used| self.hand_over(used));
        Ok(needs)
    }
}
