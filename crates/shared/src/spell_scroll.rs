//! Spell scrolls (companions' home plan PR 6, `docs/context/companions-home.md`):
//! a spell's design written on parchment in ink (`ItemKind::SpellScroll`),
//! scribed from one's own spellbook with a piece of Parchment, a bottle of
//! Ink and the spell's Mana, and read to learn the spell. Herbalists sell
//! Parchment, Ink and scrolls of spells any beginner can cast.

mod form;
mod learn;
mod scribe;
mod shop;

pub use form::{SCROLL_GRAMS, SpellScrollForm, new_item};
pub use learn::ScrollRefused;
pub use scribe::{INK_SCROLLS, PARCHMENT_GRAMS, ScribeRefused, Supplies, ink_after};
pub use shop::{beginner_spells, rolled_scroll};

#[cfg(test)]
mod tests;
