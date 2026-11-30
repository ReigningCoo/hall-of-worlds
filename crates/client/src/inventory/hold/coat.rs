//! Aiming a paste (`Target::Coat`): at a weapon or ammunition, coated with
//! its poison by `shared::coating`'s rules.

use shared::coating::coatable;
use shared::item::{Inventory, Item, ItemKind};

use super::Target;

/// `Target::Coat` for a paste held over something with an edge or a point:
/// allowed if `shared::coating` would coat it.
pub(super) fn coat_aim(inventory: &Inventory, item: &Item, under: &Item) -> Option<Target> {
    if item.top().kind != ItemKind::Paste || !coatable(under) {
        return None;
    }
    Some(Target::Coat {
        onto: under.id,
        allowed: inventory.check_coat(item.id, under.id).is_ok(),
    })
}
