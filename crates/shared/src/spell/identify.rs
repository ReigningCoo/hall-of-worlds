//! Whether a spell has an Identify step (FAB menu on items PR 2): what may
//! be cast at an item (`protocol::SpellbookAsk::CastAtItem`).

use super::{Effect, Spell, parts};

/// Whether any effect step of `spell` holds Identify, plain or reversed
/// (Conceal).
pub fn has_identify(spell: &Spell) -> bool {
    (spell.effect_steps())
        .any(|step| (parts(step).iter()).any(|(part, _)| part.effect == Effect::Identify))
}

#[cfg(test)]
mod tests;
