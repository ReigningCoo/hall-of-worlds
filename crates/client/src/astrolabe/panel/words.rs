//! What the panel says.

use shared::dark_gate::GateState;
use shared::hall::{GateCode, GatePlace};
use shared::protocol::ChosenGate;
use shared::rune::KnownRunes;
use shared::world_gate::WORLD_GATES;

use super::state::More;

/// What the address leads to.
pub(super) fn leads(gate: Option<ChosenGate>) -> String {
    let Some(gate) = gate else {
        return "No gate has this address. Leave it like this and it goes back to the last gate."
            .to_owned();
    };
    let number = GatePlace::from_number(gate.place).address().entrance() + 1;
    let how = match gate.state {
        GateState::Working => "You leave the inn opposite it.",
        GateState::Recovering { .. } => "It is recovering. You leave the inn opposite it.",
        GateState::Dark if gate.open => "It is broken, but lets you through.",
        GateState::Dark => "It is broken. You still leave the inn opposite it.",
    };
    format!("Gate {number} of {WORLD_GATES} on this planet. {how}")
}

/// Whether the rune `rune` of an address can be changed by someone who knows
/// `known`: it and another.
pub(super) fn can_change(known: KnownRunes, rune: u8) -> bool {
    known
        .iter()
        .any(|to| to != rune && known.can_change(rune, to))
}

/// What can be done, or why nothing can.
pub(super) fn hint(more: More, code: GateCode, known: KnownRunes, planets: usize) -> &'static str {
    match more {
        More::Planets if planets == 0 => "You have visited no planets yet.",
        More::Planets => "The planets you have visited:",
        More::Runes { .. } => "Change it to:",
        More::Longer(_) => "Eight different runes, in order:",
        More::Nothing => match known.iter().count() {
            0 => "You know no runes yet, so you can't change any.",
            1 => "You know one rune. Changing one takes two.",
            _ if code.0.iter().any(|&rune| known.knows(rune)) => {
                "Press a glowing rune to change it."
            }
            _ => "You know none of these runes, so you can't change them.",
        },
    }
}
