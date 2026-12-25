//! What is pressed on the panel, asked of the server, and its refusals.

use bevy::prelude::*;
use shared::astrolabe::AstrolabeAsk;
use shared::hall::GateCode;
use shared::protocol::{ClientMessage, GateNews, ServerMessage};
use shared::rune::KnownRunes;

use super::longer::{Longer, press_place};
use super::state::{More, Open, Panel};
use super::words::can_change;
use crate::common::{Astrolabe, OwnEndgame};
use crate::connection::{FromServer, ToServer};
use crate::dom::{UiEvent, UiValue};

pub(super) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    mut from_server: MessageReader<FromServer>,
    (mut astrolabe, own): (ResMut<Astrolabe>, Res<OwnEndgame>),
    mut panel: ResMut<Panel>,
    mut to_server: MessageWriter<ToServer>,
) {
    let mut refused = false;
    let mut answer = None;
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Gates(GateNews::Unmoved) => refused = true,
            ServerMessage::Gates(GateNews::Beyond(news)) => answer = Some(*news),
            _ => {}
        }
    }
    let pressed = events
        .read()
        .filter(|event| event.value == UiValue::Pressed);
    let pressed: Vec<_> = pressed
        .filter(|event| event.id.parts().0 == "astrolabe")
        .map(|event| (event.id.parts().1, event.id.index()))
        .collect();
    let Some(code) = astrolabe.code else {
        return;
    };
    // Only when there is something to change.
    let stale = |open: &Open| matches!(open.more, More::Runes { code: of, .. } if of != code);
    let nothing = !refused && answer.is_none();
    if nothing && pressed.is_empty() && !panel.0.as_ref().is_some_and(stale) {
        return;
    }
    let Some(open) = panel.0.as_mut() else {
        return;
    };
    open.refused |= refused;
    open.answer = answer.or(open.answer);
    if stale(open) {
        open.more = More::Nothing;
    }
    for button in pressed {
        open.refused = false;
        open.answer = None;
        if astrolabe.answers {
            astrolabe.answers = false;
        }
        if let Some(ask) = press(open, button, code, own.runes) {
            to_server.write(ToServer(ClientMessage::Astrolabe(ask)));
        }
    }
}

/// What a press does: shows something else under the address, or asks.
pub(super) fn press(
    open: &mut Open,
    (name, row): (&str, Option<usize>),
    code: GateCode,
    known: KnownRunes,
) -> Option<AstrolabeAsk> {
    match name {
        "back" | "on" => {
            open.more = More::Nothing;
            return Some(AstrolabeAsk::Turn {
                forward: name == "on",
            });
        }
        "window" => {
            open.more = match open.more {
                More::Planets => More::Nothing,
                _ => More::Planets,
            };
            return None;
        }
        "planet" => {
            let seed = open.planet(row?)?;
            open.more = More::Nothing;
            return Some(AstrolabeAsk::Planet { seed });
        }
        "longer" => {
            open.more = More::Longer(Longer::default());
            return None;
        }
        "dial" => {
            return match open.more {
                More::Longer(longer) => longer.full(),
                _ => None,
            };
        }
        _ => {}
    }
    if let Some(at) = numbered(name, "place") {
        press_place(open, at);
        return None;
    }
    if let Some(at) = numbered(name, "rune") {
        let rune = *code.0.get(at)?;
        let again = open.more == More::Runes { at, code };
        open.more = match can_change(known, rune) && !again {
            true => More::Runes { at, code },
            false => More::Nothing,
        };
        return None;
    }
    let to = numbered(name, "pick")? as u8;
    if let More::Longer(longer) = &mut open.more {
        if longer.takes(to, known) {
            longer.put(to);
        }
        return None;
    }
    let More::Runes { at, .. } = open.more else {
        return None;
    };
    open.more = More::Nothing;
    let from = *code.0.get(at)?;
    Some(AstrolabeAsk::Rune {
        at: at as u8,
        from,
        to,
    })
}

/// The number after `kind` in a button's name.
pub(super) fn numbered(name: &str, kind: &str) -> Option<usize> {
    name.strip_prefix(kind)?.parse().ok()
}
