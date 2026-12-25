//! Calling off an ability still winding up (`ClientMessage::CancelAbility`).

use shared::protocol::{Landed, ServerMessage, ShieldNews};

use super::super::{Client, cast};
use crate::ServerWorld;
use crate::combat::Act;

/// Calls off an ability not yet landed, costing `CANCEL_PENALTY`. `false` if gone.
pub(in crate::connections) fn cancel_ability(client: &mut Client, world: &ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(pending) = client.fight.pending.take_if(|p| p.lands_at > tick) else {
        return true;
    };
    cast::call_off(client, pending.act);
    client.call_off(tick, pending.target);
    if let Act::Relight(_) = pending.act {
        return client.tell_relight_stopped();
    }
    if let Act::Shield(_) = pending.act {
        let news = ShieldNews::CalledOff;
        return client.link.send(&ServerMessage::Shield(news));
    }
    client.link.send(&ServerMessage::AbilityLanded {
        who: None,
        target: Some(pending.target),
        landed: Landed::Cancelled,
    })
}
