//! The trap and trigger items a character carries that Set Trap could set
//! (traps plan PR 7, for the client's Set Trap panel), and where a piece may
//! be set (`TrapPiece::mounts`: a trigger only on the ground).

use super::{Mount, TrapPiece};
use crate::id::Id;
use crate::item::{Inventory, Item, Quality};
use crate::item_form::ItemForm;

/// One carried item Set Trap could set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarriedTrap {
    pub item: Id,
    pub piece: TrapPiece,
    pub quality: Quality,
}

impl CarriedTrap {
    /// `item` as one, if it is a trap or trigger item that can be set.
    pub fn of(item: &Item) -> Option<Self> {
        match &item.form {
            Some(ItemForm::Trap(form))
                if form.piece.is_item() && item.kind == form.piece.kind() =>
            {
                Some(Self {
                    item: item.id,
                    piece: form.piece,
                    quality: item.quality.unwrap_or(Quality::Common),
                })
            }
            _ => None,
        }
    }
}

impl TrapPiece {
    /// Where it can be set: a device's mounts, a trigger on the ground.
    pub const fn mounts(self) -> &'static [Mount] {
        match self {
            Self::Device(device) => device.mounts(),
            Self::Trigger(_) => &[Mount::Ground],
        }
    }
}

impl Inventory {
    /// Every trap and trigger item carried, in the order found (bags too).
    pub fn carried_traps(&self) -> Vec<CarriedTrap> {
        (self.stacks_where(|item| CarriedTrap::of(item).is_some()))
            .filter_map(|(item, _)| CarriedTrap::of(item))
            .collect()
    }
}

#[cfg(test)]
mod tests;
