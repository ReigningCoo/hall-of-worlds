//! A player's own ability begun or called off, kept for everyone who sees them
//! (`entities::Acted`, told by `entities::sync`).

use shared::ability::Ability;
use shared::combat::CANCEL_PENALTY;
use shared::id::Id;
use shared::protocol::ServerMessage;

use super::Client;
use crate::combat::{Act, Pending};
use crate::entities::Acted;

impl Client {
    /// Begins a wind-up of theirs that lands at `pending.lands_at`.
    pub(crate) fn wind_up(&mut self, pending: Pending) {
        self.fight.pending = Some(pending);
    }

    /// Whether a run of this craft is winding up: it is of the order it began
    /// with, so another isn't taken until it lands or is called off.
    pub(super) fn is_at(&self, craft: &Act) -> bool {
        let pending = self.fight.pending.as_ref();
        pending.is_some_and(|it| std::mem::discriminant(&it.act) == std::mem::discriminant(craft))
    }

    /// Sends the player their own `AbilityStarted` and keeps it for onlookers:
    /// whether the client is still there.
    pub(crate) fn tell_started(&mut self, message: &ServerMessage) -> bool {
        if let Some(acted) = Acted::of_player(self.entity_id(), message) {
            self.acted.push(acted);
        }
        self.link.send(message)
    }

    /// Calls off their wind-up at `target` at `tick`, costing `CANCEL_PENALTY`;
    /// onlookers stop seeing it.
    pub(crate) fn call_off(&mut self, tick: u64, target: Id) {
        self.energy.call_off(tick, self.speed, CANCEL_PENALTY);
        let me = self.entity_id();
        self.acted.push(Acted {
            who: me,
            // Not told with a call-off.
            ability: Ability::Attack,
            target: (target != me).then_some(target),
            lands_in: 0,
            ready_in: 0,
            cancelled: true,
            told: None,
        });
    }
}
