//! A player choosing on their own Astrolabe (endgame decisions 16 and 18;
//! `ClientMessage::Astrolabe`), by `shared::astrolabe`'s rules. An address that
//! is no gate's stands only while they are at it, and is never saved:
//! `EndgameSave::astrolabe` stays the last gate, so nobody is ever shut in.

use bevy::prelude::*;
use shared::astrolabe::{self, AstrolabeAsk, Dialled};
use shared::dark_gate::GateState;
use shared::hall::GateCode;
use shared::protocol::{GateNews, ServerMessage};

use crate::ServerWorld;
use crate::connections::Client;

/// Does what a player asks of their Astrolabe, or tells them it can't be done,
/// but never why. `false` if the client has gone.
pub(crate) fn choose_on_astrolabe(
    client: &mut Client,
    world: &ServerWorld,
    ask: AstrolabeAsk,
) -> bool {
    if ask == AstrolabeAsk::Close {
        client.put_back_astrolabe();
        return true;
    }
    if let AstrolabeAsk::Beyond(tried) = ask
        && client.at_astrolabe()
    {
        return super::beyond::try_beyond(client, world, tried);
    }
    let Some(code) = asked_code(client, ask) else {
        debug!("Refused {ask:?} of an Astrolabe");
        return client.tell_astrolabe_news(GateNews::Unmoved);
    };
    match astrolabe::dialled(code) {
        Dialled::Gate(gate) => {
            client.set_astrolabe(gate);
            let address = gate.address();
            let dark = world.dark_gates.state(address) == GateState::Dark;
            // They have just seen it broken, whichever way they stand.
            if dark && !client.can_cross(&world.dark_gates, address) {
                return crate::quests::tutorial::ask_about_gates(client);
            }
            true
        }
        Dialled::Nowhere => {
            client.endgame.nowhere = Some(code);
            client.tell_astrolabe_news(GateNews::NoGate(code))
        }
    }
}

/// The address there would be after `ask`, if they may.
fn asked_code(client: &Client, ask: AstrolabeAsk) -> Option<GateCode> {
    if !client.at_astrolabe() {
        return None;
    }
    let gate = client.astrolabe();
    match ask {
        AstrolabeAsk::Turn { forward } => Some(astrolabe::turned(gate, forward).code()),
        AstrolabeAsk::Planet { seed } => {
            let visited = client.has_visited_planet(seed);
            let gate = astrolabe::planet_gate(seed).filter(|_| visited)?;
            Some(gate.code())
        }
        AstrolabeAsk::Rune { at, from, to } => {
            let now = client.endgame.nowhere.unwrap_or(gate.code());
            astrolabe::changed(now, client.endgame.saved.runes, (at, from, to))
        }
        AstrolabeAsk::Beyond(_) | AstrolabeAsk::Close => None,
    }
}

impl Client {
    /// Whether they stand at the Astrolabe.
    pub(super) fn at_astrolabe(&self) -> bool {
        let visit = self.visit.as_ref().filter(|visit| visit.id().is_inn());
        visit.is_some_and(|visit| astrolabe::in_reach(visit.index(), visit.spot()))
    }

    /// Runes that are no gate's go, and the last gate is told again.
    pub(super) fn put_back_astrolabe(&mut self) {
        if self.endgame.nowhere.take().is_some() {
            self.endgame.told_astrolabe = None;
            self.endgame.look_at = 0;
        }
    }

    /// The same, once they are no longer at it. Looked at every tick.
    pub(super) fn leave_astrolabe(&mut self) {
        if self.endgame.nowhere.is_some() && !self.at_astrolabe() {
            self.put_back_astrolabe();
        }
    }

    /// Whether they can't leave the inn, their Astrolabe being set to no gate.
    pub(crate) fn shut_in_by_astrolabe(&mut self) -> bool {
        self.leave_astrolabe();
        self.endgame.nowhere.is_some()
    }

    /// Tells them so, and sets it back, so that the next try lets them out.
    pub(crate) fn tell_shut_in(&mut self) -> bool {
        self.put_back_astrolabe();
        self.tell_astrolabe_news(GateNews::ShutIn)
    }

    pub(super) fn tell_astrolabe_news(&self, news: GateNews) -> bool {
        self.link.send(&ServerMessage::Gates(news))
    }
}
