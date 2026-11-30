//! `Coating`: the poison on a coated item (`Item::coating`), and how many hits
//! it has left.

use serde::{Deserialize, Serialize};

use crate::id::Id;
use crate::item::{Inventory, Item, Quality};
use crate::potion::Contents;

/// Hits a coating on a melee weapon (or a blade thrown) lasts: the poison
/// wiped off a little by each (Claude's proposal, 2026-11-30).
pub const WEAPON_HITS: u8 = 3;
/// Hits a coating on one piece of ammunition or a thrown dart lasts: the one
/// it lands with.
pub const AMMO_HITS: u8 = 1;

/// The poison on a coated item: the paste's harmful doses, the paste's
/// quality (how long its weakening lasts) and the hits left.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Coating {
    pub contents: Contents,
    pub quality: Quality,
    pub hits: u8,
}

impl Item {
    /// The poison on it (the stack's top's, as every one in a stack is alike).
    pub fn coating(&self) -> Option<&Coating> {
        self.top().coating.as_ref()
    }

    /// A hit with it used one of its coating's hits: the coating it had then,
    /// for the wound, the coating gone once none are left. Only this item,
    /// not a stack above it.
    pub fn spend_coating(&mut self) -> Option<Coating> {
        let coating = self.coating.clone()?;
        let hits = coating.hits.saturating_sub(1);
        match hits {
            0 => self.coating = None,
            _ => {
                self.coating = Some(Coating {
                    hits,
                    ..coating.clone()
                })
            }
        }
        Some(coating)
    }
}

impl Inventory {
    /// A hit with carried `id` used one of its coating's hits (`spend_coating`).
    pub fn spend_coating(&mut self, id: Id) -> Option<Coating> {
        self.find_mut(id)?.spend_coating()
    }
}
