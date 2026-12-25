//! The gate each character's Astrolabe is set to (endgame decisions 13 and
//! 17): the one they step out of The Way Inn opposite, whatever has happened
//! to it since. Set by going through a gate, by dying and by the player's own
//! choosing (`choosing.rs`). The last of these wins, so what the Astrolabe
//! shows is always where they come out.

use shared::dark_gate::GateState;
use shared::hall::{self, GatePlace};
use shared::inn;
use shared::protocol::{ChosenGate, GateNews, ServerMessage};
use shared::spot::Spot;

use crate::ServerWorld;
use crate::connections::Client;

/// How near its window can be made out, in cells (Claude's guess): from the
/// whole foyer, and from just inside the main room.
const PLAIN_IN_INN: i64 = 4;

impl Client {
    /// Sets their Astrolabe to a gate. Any gate of the Hall will do: they are
    /// let out opposite it even while it is dark.
    pub(crate) fn set_astrolabe(&mut self, gate: GatePlace) {
        self.put_back_astrolabe();
        let number = Some(gate.number());
        if self.endgame.saved.astrolabe != number {
            self.endgame.saved.astrolabe = number;
            self.unsaved = true;
            // In the inn they are told at once.
            self.endgame.look_at = 0;
        }
    }

    /// The same, if it is set to none yet: `gate` is worked out only then.
    pub(crate) fn set_new_astrolabe(&mut self, gate: impl FnOnce(&Self) -> GatePlace) {
        if self.endgame.saved.astrolabe.is_none() {
            let gate = gate(self);
            self.set_astrolabe(gate);
        }
    }

    /// The gate it is set to: the Hall's first, if none yet.
    pub(crate) fn astrolabe(&self) -> GatePlace {
        GatePlace::from_number(self.endgame.saved.astrolabe.unwrap_or(0))
    }

    /// Where on the Hall's walkway they step out of the inn.
    pub(crate) fn inn_exit(&self) -> Spot {
        Spot::middle_of(hall::inn_exit(self.astrolabe()))
    }
}

/// Tells someone in the inn the gate theirs is set to, if that or the gate has
/// changed; and sends them to ask Garrick about it if they see it broken.
pub(super) fn tell_astrolabe(client: &mut Client, world: &ServerWorld) {
    if !crate::sites::in_inn(client) {
        return;
    }
    if client.endgame.nowhere.is_some() {
        return;
    }
    let address = client.astrolabe().address();
    let state = world.dark_gates.state(address);
    let chosen = ChosenGate {
        place: address.place().number(),
        state,
        open: client.can_cross(&world.dark_gates, address),
    };
    if state == GateState::Dark && !chosen.open && sees_window(client) {
        crate::quests::tutorial::ask_about_gates(client);
    }
    if client.endgame.told_astrolabe != Some(chosen) {
        let news = GateNews::Astrolabe(chosen);
        client.link.send(&ServerMessage::Gates(news));
        client.endgame.told_astrolabe = Some(chosen);
    }
}

/// Whether they have the Astrolabe's face plainly in sight.
fn sees_window(client: &mut Client) -> bool {
    let cone = client.cone();
    let Some(visit) = client.visit.as_mut() else {
        return false;
    };
    if visit.index() != inn::GROUND {
        return false;
    }
    let (x, y) = visit.position();
    let astrolabe = inn::astrolabe();
    astrolabe.cells().any(|(cell_x, cell_y)| {
        let near = (cell_x - x).max((cell_y - y).abs()) <= PLAIN_IN_INN;
        let before = x < cell_x;
        let ahead = cone.is_none_or(|cone| cone.sees_cell((cell_x, cell_y)));
        near && before && ahead && visit.can_see(cell_x, cell_y)
    })
}
