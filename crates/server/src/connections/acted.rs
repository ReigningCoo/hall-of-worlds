//! A player's own ability begun or called off, kept for everyone who sees them
//! (`entities::Acted`, told by `entities::sync`).

use shared::ability::Ability;
use shared::combat::CANCEL_PENALTY;
use shared::id::Id;
use shared::protocol::ServerMessage;

use super::Client;
use crate::entities::Acted;

impl Client {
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
        self.energy.cancel(tick, self.speed, CANCEL_PENALTY);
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
