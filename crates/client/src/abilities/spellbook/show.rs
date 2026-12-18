//! Showing the Grimoire: its document put in the page when the Magic panel
//! makes it, the list again whenever the book or what a spell costs changes
//! (`craft_panel::show_book`), and the question while a spell's removal is
//! asked about.

use bevy::prelude::*;
use shared::lang::Lang;
use shared::spell::{BookSpell, SpellKey, auto_name, spell_cost};

use super::markup::SPELLBOOK;
use super::{FORM, SpellbookTab, spell_id};
use crate::character::CharacterSheet;
use crate::common::{SpellsPage, Wording};
use crate::craft_panel::{BookRow, show_asking, show_book};
use crate::dom::{Dom, document_in};

/// Puts the tab's document in each new Grimoire page.
pub(in crate::abilities) fn spawn_spellbook(
    pages: Query<Entity, Added<SpellsPage>>,
    mut tab: ResMut<SpellbookTab>,
    mut commands: Commands,
) {
    for page in &pages {
        tab.document = Some(commands.spawn(document_in(&SPELLBOOK, page)).id());
    }
}

/// The list, drawn again when the book, the Mana spells cost or the words
/// change, or into a new document; and the question. Nothing while the
/// Magic panel, and so the page, is closed.
pub(in crate::abilities) fn show_spellbook(
    mut tab: ResMut<SpellbookTab>,
    (sheet, wording): (Res<CharacterSheet>, Res<Wording>),
    entities: Query<()>,
    mut dom: Dom,
) {
    let Some(document) = tab.document.filter(|document| entities.contains(*document)) else {
        return;
    };
    let skills = Some(&sheet.0.skills);
    // The book lists favourites first.
    let book: Vec<(BookSpell, u32)> = (sheet.0.spellbook.iter())
        .map(|kept| (kept.clone(), spell_cost(&kept.spell, skills).shown()))
        .collect();
    let fresh = tab.drawn_in != Some(document);
    if fresh || tab.listed != book || wording.is_changed() {
        let rows: Vec<BookRow> = (book.iter())
            .map(|(kept, cost)| row(kept, *cost, &wording.0))
            .collect();
        show_book(&mut dom, FORM, &rows);
        tab.listed = book;
        tab.drawn_in = Some(document);
        tab.drawn += 1;
    }
    if fresh || tab.shown != tab.asking {
        let question = tab.asking.as_ref().map(|spell| {
            let name = (sheet.0.spellbook.get(spell))
                .and_then(|kept| kept.name.clone())
                .unwrap_or_else(|| auto_name(spell, &wording.0));
            format!("Take {name} out of your spellbook? It is gone for good.")
        });
        show_asking(&mut dom, FORM, question.as_deref());
        tab.shown = tab.asking.clone();
    }
}

/// One row: the spell's picture, its name, what it costs (and the automatic
/// name, if it has its own), and whether it is a favourite.
fn row(kept: &BookSpell, cost: u32, lang: &Lang) -> BookRow {
    let auto = auto_name(&kept.spell, lang);
    let (name, about) = match &kept.name {
        Some(own) => (own.clone(), format!("{auto}, {cost} Mana")),
        None => (auto, format!("{cost} Mana")),
    };
    BookRow {
        picture: spell_id(SpellKey::of(&kept.spell)),
        name,
        about,
        favourite: kept.favourite,
        ..BookRow::default()
    }
}
