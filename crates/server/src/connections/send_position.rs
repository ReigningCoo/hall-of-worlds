//! Telling a client where the server has the player after its steps.

use shared::protocol::ServerMessage;

use super::Client;

impl Client {
    /// If steps arrived this tick, tells the client where the player is
    /// after the last of them. `false` if the client has gone.
    pub(super) fn send_position(&mut self) -> bool {
        let Some(step) = self.steps.last.take() else {
            return true;
        };
        // In the map's measure: units on levels and in the Hall.
        let (x, y) = match (&self.visit, self.character.hall) {
            (Some(visit), _) => (visit.spot().x, visit.spot().y),
            (None, Some(at)) => {
                let at = crate::hall::as_sent(self, at);
                (at.x, at.y)
            }
            (None, None) => self.world_position(),
        };
        let map = self.map;
        self.link.send(&ServerMessage::Position { map, step, x, y })
    }
}
