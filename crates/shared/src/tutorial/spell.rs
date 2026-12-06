//! The spell Garrick writes into a player's spellbook for "A Little Light".

use crate::spell::{Effect, Spell, Step};

/// Light on the caster, effects only, so it can be cast inside the inn
/// (which refuses spells with a where step).
pub fn given_spell() -> Spell {
    Spell::new(vec![Step::effects(&[(Effect::Light, 1)])])
}
