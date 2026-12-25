//! Going through a gate that is broken: a dark one refuses anyone it is dark
//! for, from either side, and a recovering one lets everyone through, teaching
//! whoever crosses back into the Hall a rune.

use bevy::prelude::*;
use shared::dark_gate::GateState;
use shared::hall::GateAddress;
use shared::protocol::{GateNews, ServerMessage};

use super::GateStore;
use crate::connections::Client;

impl Client {
    /// Whether this gate lets the player through now.
    pub(crate) fn can_cross(&self, gates: &GateStore, gate: GateAddress) -> bool {
        gates.state(gate) != GateState::Dark || self.past_dark_gates()
    }

    /// Tells the player that the gate they tried is dark. `false` if the
    /// client has gone.
    pub(crate) fn told_dark(&self) -> bool {
        self.link.send(&ServerMessage::Gates(GateNews::Dark))
    }

    /// The player has walked onto the floor of a gate that is dark for them
    /// (or with `None`, isn't on one's): told so once, however much they move
    /// about on it. `false` if the client has gone.
    pub(crate) fn stands_in_dark(&mut self, gate: Option<GateAddress>) -> bool {
        let place = gate.map(|gate| gate.place().number());
        if self.endgame.refused_by == place {
            return true;
        }
        self.endgame.refused_by = place;
        place.is_none() || self.told_dark()
    }

    /// The player is crossing back into the Hall through this gate: while it
    /// recovers they learn the first rune of its code they don't know, once
    /// each time it is relit (owner). `false` if the client has gone.
    pub(crate) fn learn_from(&mut self, gates: &GateStore, gate: GateAddress) -> bool {
        if !matches!(gates.state(gate), GateState::Recovering { .. }) {
            return true;
        }
        let planet = gate.seed();
        let Some(relit) = gates.last_relit(planet) else {
            return true;
        };
        let own = &mut self.endgame.saved;
        if own.learnt.get(&planet) == Some(&relit.at) {
            return true;
        }
        let Some(rune) = own.runes.first_unknown(gate.place().code()) else {
            return true;
        };
        own.runes.learn(rune);
        own.learnt.insert(planet, relit.at);
        self.unsaved = true;
        info!("{} learnt a rune", self.in_log());
        self.tell_own(Some(rune))
    }
}
