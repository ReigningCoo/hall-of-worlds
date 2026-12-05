//! Aiming Salt (`Target::Salt`): at a cut of meat or a raw hide, salted by
//! `shared::durability`'s rules.

use shared::durability::saltable;
use shared::item::{Inventory, Item, ItemKind};

use super::Target;

/// `Target::Salt` for Salt held over unsalted meat or a raw hide: allowed if
/// `shared::durability` would salt it.
pub(super) fn salt_aim(inventory: &Inventory, item: &Item, under: &Item) -> Option<Target> {
    if item.top().kind != ItemKind::Salt || !saltable(under.top()) {
        return None;
    }
    Some(Target::Salt {
        onto: under.id,
        allowed: inventory.check_salt(item.id, under.id).is_ok(),
    })
}
