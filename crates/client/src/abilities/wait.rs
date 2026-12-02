//! The wait before the player can act again, drawn over the action bar's
//! abilities: each slot's shade (`dom::SlotPart::Shade`) drains away from the
//! top as the wait ends. Every
//! ability waits alike, as they share the player's energy; Defend's slot
//! waits for its own recharge too, whichever is longer (`defend.rs`).

use bevy::prelude::*;
use shared::ability::{Ability, BarThing};

use super::defend::recharge_left;
use crate::character::CharacterSheet;
use crate::common::{OwnAbility, ServerTick};
use crate::dom::{AbilitySlotShown, SlotPart};

/// How much of the wait is left, from 1 when it began to 0 when it is over.
pub(super) fn wait_left(own: &OwnAbility, now: f64) -> f32 {
    let whole = own.ready - own.started;
    if whole <= 0.0 || now >= own.ready {
        return 0.0;
    }
    ((own.ready - now) / whole).clamp(0.0, 1.0) as f32
}

/// Sizes every shade to the wait left.
pub(super) fn show_wait(
    own: Res<OwnAbility>,
    time: Res<Time>,
    (sheet, clock): (Res<CharacterSheet>, Res<ServerTick>),
    slots: Query<&AbilitySlotShown>,
    mut shades: Query<(&mut Node, &SlotPart)>,
) {
    let now = time.elapsed_secs_f64();
    let left = wait_left(&own, now);
    let recharge = recharge_left(&sheet.0, &clock, now);
    for (mut node, part) in &mut shades {
        let SlotPart::Shade(slot) = part else {
            continue;
        };
        let defend = BarThing::Ability(Ability::Defend);
        let is_defend = (slots.get(*slot).ok())
            .and_then(|shown| shown.thing.as_ref())
            .is_some_and(|shown| shown.thing == defend);
        let left = if is_defend { left.max(recharge) } else { left };
        let height = percent(left * 100.0);
        if node.height != height {
            node.height = height;
        }
    }
}
