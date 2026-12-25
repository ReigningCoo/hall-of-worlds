//! Making the panel say what the server says the Astrolabe is set to, only when
//! something on it changes. Its pictures are `paint.rs`'s.

use bevy::prelude::*;
use shared::astrolabe::visited_planets;
use shared::hall::{CODE_LENGTH, GateCode, GatePlace, RUNES};
use shared::protocol::{BeyondNews, ChosenGate};
use shared::rune::KnownRunes;

use super::longer::show_longer;
use super::state::{More, Open, Panel};
use super::words::{can_change, hint, leads};
use crate::common::{Astrolabe, OwnEndgame};
use crate::dom::Dom;
use crate::hall_view::VisitedGates;

/// Everything on show.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::astrolabe) struct Shown {
    pub(super) code: GateCode,
    pub(super) gate: Option<ChosenGate>,
    pub(super) known: KnownRunes,
    pub(super) more: More,
    planets: Vec<u32>,
    refused: bool,
    pub(super) answer: Option<BeyondNews>,
}

impl Shown {
    /// The planet the gate shown is on, by seed.
    pub(super) fn planet(&self) -> Option<u32> {
        let gate = self.gate?;
        Some(GatePlace::from_number(gate.place).address().seed())
    }

    /// The runes the one being changed could be, or the longer address takes.
    pub(super) fn offers(&self, rune: u8) -> bool {
        let at = match self.more {
            More::Runes { at, .. } => at,
            More::Longer(longer) => return longer.takes(rune, self.known),
            _ => return false,
        };
        let from = self.code.0.get(at).copied();
        from.is_some_and(|from| rune != from && self.known.can_change(from, rune))
    }
}

pub(super) fn show_panel(
    (astrolabe, own): (Res<Astrolabe>, Res<OwnEndgame>),
    visited: Res<VisitedGates>,
    mut panel: ResMut<Panel>,
    mut dom: Dom,
) {
    let changed =
        panel.is_changed() || astrolabe.is_changed() || own.is_changed() || visited.is_changed();
    if !changed {
        return;
    }
    let (Some(open), Some(code)) = (panel.bypass_change_detection().0.as_mut(), astrolabe.code)
    else {
        return;
    };
    let now = Shown {
        code,
        gate: astrolabe.gate,
        known: own.runes,
        more: open.more,
        planets: visited_planets(visited.0.iter().copied())
            .into_iter()
            .collect(),
        refused: open.refused,
        answer: open.answer,
    };
    if open.shown.as_ref() == Some(&now) {
        return;
    }
    show_address(&now, &mut dom);
    show_planets(open, &now, &mut dom);
    show_picks(&now, &mut dom);
    show_longer(&now, &mut dom);
    open.shown = Some(now);
    // For `paint`.
    panel.set_changed();
}

fn show_address(now: &Shown, dom: &mut Dom) {
    dom.set_text("astrolabe/leads", leads(now.gate));
    let hint = hint(now.more, now.code, now.known, now.planets.len());
    dom.set_text("astrolabe/hint", hint);
    dom.set_flag("astrolabe/refused", "hidden", !now.refused);
    for at in 0..CODE_LENGTH {
        let id = format!("astrolabe/rune{at}");
        let chosen = matches!(now.more, More::Runes { at: chosen, .. } if chosen == at);
        dom.set_flag(&id, "disabled", !can_change(now.known, now.code.0[at]));
        dom.set_flag(&id, "selected", chosen);
    }
}

/// The list of planets, filled only when they or which is shown change.
fn show_planets(open: &mut Open, now: &Shown, dom: &mut Dom) {
    dom.set_flag(
        "astrolabe/planets_scroll",
        "hidden",
        now.more != More::Planets || now.planets.is_empty(),
    );
    if now.more != More::Planets {
        return;
    }
    if open.planets != now.planets {
        dom.empty("astrolabe/planets");
        for at in 0..now.planets.len() {
            dom.copy_template("astrolabe/row", "astrolabe/planets", at);
        }
        open.planets = now.planets.clone();
    }
    let shown = now.planet();
    for (at, &planet) in now.planets.iter().enumerate() {
        let chosen = shown == Some(planet);
        dom.set_flag(&format!("astrolabe/planet.{at}"), "selected", chosen);
        let words = if chosen { "Shown now" } else { "" };
        dom.set_text(&format!("astrolabe/here.{at}"), words);
    }
}

fn show_picks(now: &Shown, dom: &mut Dom) {
    let choosing = matches!(now.more, More::Runes { .. } | More::Longer(_));
    dom.set_flag("astrolabe/picks", "hidden", !choosing);
    if !choosing {
        return;
    }
    for rune in 0..RUNES.len() as u8 {
        let id = format!("astrolabe/pick{rune}");
        dom.set_flag(&id, "hidden", !now.offers(rune));
    }
}
