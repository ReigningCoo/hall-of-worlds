//! A mob made with something that shoots gets ammunition for it
//! (`shared::mob::mob_ammo`): one stack in what it carries.

use shared::item::{Inventory, MadeAt, Quality, StackLimits};
use shared::mob::mob_ammo;

/// Gives `carrying` ammunition for the ranged weapon it holds, if it shoots
/// and there is room.
pub(in super::super) fn with_ammo(carrying: &mut Inventory, made_at: MadeAt) {
    let Some(held) = carrying.held_launcher() else {
        return;
    };
    let Some((kind, count)) = held.ranged().and_then(mob_ammo) else {
        return;
    };
    let quality = Quality::Common;
    let mut stack = crate::connections::made_for(carrying, kind, None, false, quality, made_at);
    stack.count = count;
    let _ = carrying.give(stack, StackLimits::NONE, &mut crate::ids::new_id);
}
