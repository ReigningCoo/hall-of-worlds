//! A spellbook as a mob's magic (companions' home plan PR 5): a hireling
//! keeps its own `spell::Spellbook`, written once from the magic its job
//! and id rolled (`book_of`), and casts from it by its own skill sheet
//! (`MobMagic::from_book`), so only the spells its Magic skills unlock, as
//! a player's.

use super::{Grimoire, GrimoireSpell, MagicStyle, MobMagic, roles_of};
use crate::skill::{SkillId, Skills};
use crate::spell::{SpellKey, Spellbook, check};

/// A book holding `magic`'s spells, its first spell listed first, each
/// under its automatic name.
pub fn book_of(magic: &MobMagic) -> Spellbook {
    let mut book = Spellbook::empty();
    // `store` puts each at the front, so the last goes in first.
    for known in magic.spells.iter().rev() {
        // Every rolled spell passes for the skills rolled with it, and is a
        // design no book holds twice.
        let _ = book.store(known.spell.clone(), None, Some(&magic.skills));
    }
    book
}

impl MobMagic {
    /// The magic of a caster with `book`, casting in `style` with `skills`:
    /// every spell in the book `spell::check` passes for those skills, in
    /// the book's order, each with its roles (`roles_of`) and the grimoire's
    /// key where it holds the design (else `book_` and its `SpellKey`);
    /// `None` when it can cast none of them.
    pub fn from_book(
        book: &Spellbook,
        style: MagicStyle,
        skills: &Skills,
        grimoire: &Grimoire,
    ) -> Option<Self> {
        let spells: Vec<GrimoireSpell> = (book.iter())
            .filter(|kept| check(&kept.spell, Some(skills)).is_ok())
            .map(|kept| GrimoireSpell {
                key: key_of(&kept.spell, grimoire),
                roles: roles_of(&kept.spell, grimoire),
                spell: kept.spell.clone(),
            })
            .filter(|known| !known.roles.is_empty())
            .collect();
        if spells.is_empty() {
            return None;
        }
        let magic_percent = SkillId::find("magic").map_or(0, |id| skills.percent(id));
        Some(Self {
            style,
            magic_percent,
            spells,
            skills: skills.clone(),
        })
    }
}

fn key_of(spell: &crate::spell::Spell, grimoire: &Grimoire) -> String {
    match grimoire.iter().find(|known| known.spell == *spell) {
        Some(known) => known.key.clone(),
        None => format!("book_{:016x}", SpellKey::of(spell).0),
    }
}
