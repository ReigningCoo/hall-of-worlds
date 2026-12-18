//! The scrolls herbalists sell (and Give Item rolls): spells any beginner
//! can cast, one effect step on the caster with no where (Claude's choice of
//! which: helpful ones only).

use super::SpellScrollForm;
use crate::rng::Seed;
use crate::spell::{Effect, Spell, Step};

/// The spells a bought scroll may hold, each as likely.
pub fn beginner_spells() -> Vec<Spell> {
    let one = |effects: &[(Effect, u8)]| Spell::new(vec![Step::effects(effects)]);
    vec![
        one(&[(Effect::Heal, 1)]),
        one(&[(Effect::Light, 1)]),
        one(&[(Effect::Warding, 1)]),
        one(&[(Effect::Blessing, 1)]),
        one(&[(Effect::Haste, 1)]),
        one(&[(Effect::Levitate, 1)]),
        // Earth reversed: Stoneskin.
        one(&[(Effect::Void, 1), (Effect::Earth, 1)]),
    ]
}

/// A scroll of one of `beginner_spells`, rolled from the seed.
pub fn rolled_scroll(seed: Seed) -> SpellScrollForm {
    let spells = beginner_spells();
    let at = seed.derive("spell scroll").value() % spells.len() as u64;
    SpellScrollForm {
        spell: spells[at as usize].clone(),
    }
}
