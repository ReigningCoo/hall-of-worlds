//! Changing the spellbook (`shared::spell::Spellbook`, magic plan PR 4).

use serde::{Deserialize, Serialize};

use crate::spell::Spell;

/// A client asking to change its spellbook, at once (it takes no time).
/// Answered with `Sheet` (the book is on it), whether or not it could be done;
/// refusals are only logged, as the client checks the same rules first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellbookAsk {
    /// Keep a design, checked against the caster's skills (`spell::check`),
    /// under the player's own name or the automatic one (`None`).
    Store { spell: Spell, name: Option<String> },
    /// Swap a spell in the book for a changed design (the Magic panel's
    /// Replace), checked as `Store` is, keeping its place, whether it is a
    /// favourite and its slots on the action bar; under the player's own
    /// name or the automatic one (`None`).
    Replace {
        old: Spell,
        spell: Spell,
        name: Option<String>,
    },
    /// Give a spell in the book the player's own name, or the automatic one.
    Rename { spell: Spell, name: Option<String> },
    /// Mark a spell a favourite, or not.
    Favourite { spell: Spell, favourite: bool },
    /// Take a spell out of the book.
    Remove { spell: Spell },
    /// Cast a spell in the book (magic plan PR 5) at a creature, or with no
    /// `target` at the caster or ahead. Not at once, unlike the rest: queued
    /// as `UseAbility(Magic)`, answered with `AbilityStarted` or nothing, its
    /// steps landing as `AbilityLanded`s.
    Cast {
        spell: crate::spell::SpellKey,
        target: Option<crate::id::Id>,
    },
    /// Cast a design as it is, kept in the book or not (the spell design
    /// panel's Cast): checked and queued as `Cast` is, by the same rules.
    CastDesign {
        spell: Spell,
        target: Option<crate::id::Id>,
    },
    /// Cast a spell in the book that has an Identify step (`spell::has_identify`)
    /// at an item carried, worn or lying in reach (FAB menu on items PR 2):
    /// checked and queued as `Cast` is; its Identify (or Conceal) lands on
    /// that item alone, the rest of the spell on the caster.
    CastAtItem {
        spell: crate::spell::SpellKey,
        item: crate::id::Id,
    },
    /// Write a spell in the book onto a scroll (companions' home PR 6): a
    /// carried piece of Parchment, a bottle of Ink and the spell's Mana
    /// (`shared::spell_scroll`), the scroll given carried or at the feet.
    Scribe { spell: crate::spell::SpellKey },
    /// Learn the spell on a carried scroll, or one lying in reach, using one
    /// up (`Spellbook::learn_scroll`); a known one is kept.
    Learn { item: crate::id::Id },
}
