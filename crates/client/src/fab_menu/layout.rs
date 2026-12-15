//! Which items go where, apart from Bevy: the first ring by slot, a group's
//! submenu, each with its angles.

use crate::common::FabItem;

use super::geometry::{MOST, STEP, angle, submenu_angles};

/// A ring of items: indices into the offered items, and each one's angle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ring {
    pub items: Vec<usize>,
    pub angles: Vec<f32>,
}

impl Ring {
    /// Which ring place an item (by key) has.
    pub fn place_of(&self, items: &[FabItem], key: &str) -> Option<usize> {
        self.items.iter().position(|&i| items[i].key == key)
    }
}

/// Indices of `items` matching `keep`, by slot (ties as offered).
fn sorted(items: &[FabItem], keep: impl Fn(&FabItem) -> bool) -> Vec<usize> {
    let mut found: Vec<usize> = (0..items.len()).filter(|&i| keep(&items[i])).collect();
    found.sort_by_key(|&i| (items[i].slot, i));
    found
}

/// The first ring: items in no group, by slot, from 12 o'clock, at most `MOST`.
pub fn first_ring(items: &[FabItem]) -> Ring {
    let mut found = sorted(items, |item| item.group.is_none());
    found.truncate(MOST);
    let angles = (0..found.len()).map(|i| angle(0.0, i, STEP)).collect();
    Ring {
        items: found,
        angles,
    }
}

/// Whether an item opens a submenu: others name it as their group.
pub fn is_group(items: &[FabItem], key: &str) -> bool {
    items.iter().any(|item| item.group.as_deref() == Some(key))
}

/// Whether any item opens a submenu.
pub fn has_groups(items: &[FabItem]) -> bool {
    items.iter().any(|item| item.group.is_some())
}

/// A group's submenu, starting at its group item's angle `parent`.
pub fn submenu(items: &[FabItem], group: &str, parent: f32) -> Ring {
    let found = sorted(items, |item| item.group.as_deref() == Some(group));
    let angles = submenu_angles(parent, found.len());
    Ring {
        items: found,
        angles,
    }
}

#[cfg(test)]
mod tests;
