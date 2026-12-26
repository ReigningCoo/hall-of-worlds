//! Going through a gate that is broken: a dark one refuses anyone it is dark
//! for, from either side, and a recovering one lets everyone through, teaching
//! whoever crosses back into the Hall a rune.

use bevy::prelude::*;
use shared::dark_gate::{GateState, RECOVERY_TICKS};
use shared::hall::GateAddress;
use shared::protocol::{GateNews, ServerMessage};
use shared::rune::learn_from_gate;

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
    /// recovers they learn the first rune of its code they don't know, and a
    /// little of the others, once each time it is relit (owner). `now` is the
    /// action clock. `false` if the client has gone.
    pub(crate) fn learn_from(&mut self, gates: &GateStore, gate: GateAddress, now: u64) -> bool {
        if !matches!(gates.state(gate), GateState::Recovering { .. }) {
            return true;
        }
        let planet = gate.seed();
        let Some(relit) = gates.last_relit(planet) else {
            return true;
        };
        let learnt = &mut self.endgame.saved.learnt;
        if learnt.get(&planet) == Some(&relit.at) {
            return true;
        }
        // Those whose hour was over before this one began teach no more.
        learnt.retain(|_, at| at.saturating_add(RECOVERY_TICKS) > relit.at);
        learnt.insert(planet, relit.at);
        let rune = learn_from_gate(&mut self.sheet.skills, gate.place().code());
        self.unsaved = true;
        if rune.is_some() {
            info!("{} learnt a rune", self.in_log());
        }
        self.send_sheet(now) && self.tell_own(rune)
    }
}
