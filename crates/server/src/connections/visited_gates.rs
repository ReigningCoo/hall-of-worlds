//! The World Gates a character has gone through, which their client draws
//! with orange water: kept by the Hall gate each pair is, so going through
//! either side marks both.

use shared::hall::GatePlace;
use shared::protocol::ServerMessage;

use super::Client;

impl Client {
    /// Whether the player has gone through this Hall gate, either way.
    pub(crate) fn has_been_through(&self, place: GatePlace) -> bool {
        self.gates.contains(&place.number())
    }

    /// The player has gone through the gates of Hall gate `place` (a
    /// `GatePlace::number`): remembered, and the client told if it is new.
    /// Their Astrolabe is set to it, new or not. `false` if the client has
    /// gone.
    pub(crate) fn went_through(&mut self, place: u32) -> bool {
        self.set_astrolabe(GatePlace::from_number(place));
        if !self.gates.insert(place) {
            return true;
        }
        self.unsaved = true;
        self.send_visited_gates()
    }

    /// Tells the client every gate the player has gone through.
    pub(super) fn send_visited_gates(&self) -> bool {
        let places = self.gates.iter().copied().collect();
        self.link.send(&ServerMessage::VisitedGates(places))
    }
}
