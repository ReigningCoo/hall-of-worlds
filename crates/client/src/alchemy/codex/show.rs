//! Showing the Codex tab: the book's form put in the panel's `book_page`,
//! which page is shown, the question while a removal is asked about, and
//! the list again whenever the book, the Alchemy skill or whether a run is
//! under way changes (`craft_panel::show_book`): each row what its formula
//! makes, its name in ink, its steps, and a note if the rules no longer
//! allow it; Make greyed while a run is under way.

use bevy::prelude::*;
use shared::alchemy::{AlchemySkills, FormulaStep};
use shared::recipe::{Entry, Own};

use super::super::bench::Bench;
use super::markup::CODEX_BOOK;
use super::picture::{keep_picture, planned};
use super::{Codex, CodexPage, FORM, TABS, in_codex};
use crate::character::CharacterSheet;
use crate::common::{HerbTable, KnownItems};
use crate::craft_panel::{BookRow, show_asking, show_book, show_tab};
use crate::dom::{Dom, document_in};

/// Puts the book's form in each new Alchemy panel's `book_page`.
pub(in crate::alchemy) fn spawn_book(
    pages: Query<Entity, Added<CodexPage>>,
    mut codex: ResMut<Codex>,
    mut commands: Commands,
) {
    for page in &pages {
        codex.book = Some(commands.spawn(document_in(&CODEX_BOOK, page)).id());
    }
}

pub(in crate::alchemy) fn show_codex(
    bench: Res<Bench>,
    mut codex: ResMut<Codex>,
    (sheet, table): (Res<CharacterSheet>, Res<HerbTable>),
    mut known: ResMut<KnownItems>,
    entities: Query<()>,
    mut dom: Dom,
) {
    let Some(document) = bench.document else {
        return;
    };
    if codex.document != Some(document) {
        // A panel just opened: on its Mix tab, the list drawn afresh.
        codex.document = Some(document);
        codex.tab = 0;
        codex.asking = None;
        codex.drawn_for = None;
        codex.listed.clear();
    }
    if codex.is_changed() {
        show_tab(&mut dom, "alchemy", TABS, codex.tab);
        show_asking(&mut dom, FORM, question(codex.asking.as_ref()).as_deref());
    }
    let Some(book_form) = codex.book.filter(|book| entities.contains(*book)) else {
        return;
    };
    // Drawn already, and nothing the list goes by has changed since.
    let drawn = (codex.drawn_for).is_some_and(|(form, ..)| form == book_form);
    let changed =
        codex.is_changed() || bench.is_changed() || sheet.is_changed() || table.is_changed();
    if drawn && !changed {
        return;
    }
    let skills = AlchemySkills::of(&sheet.0.skills);
    let book: Vec<Entry> = (sheet.0.book.listed())
        .filter(|entry| in_codex(entry))
        .cloned()
        .collect();
    let now = Some((book_form, skills.alchemy_percent(), bench.is_running()));
    if codex.listed == book && codex.drawn_for == now && !table.is_changed() {
        return;
    }
    codex.drawn_for = now;
    let rows: Vec<BookRow> = (book.iter().enumerate())
        .map(|(at, entry)| row(&mut known, (at, entry), &table, skills))
        .collect();
    show_book(&mut dom, FORM, &rows);
    for at in 0..rows.len() {
        let make = format!("{FORM}/load.{at}");
        dom.set_flag(&make, "disabled", bench.is_running());
    }
    codex.listed = book;
}

/// One row: what it makes, its name, its steps, a note if the rules no
/// longer allow it.
fn row(
    known: &mut KnownItems,
    (at, entry): (usize, &Entry),
    table: &HerbTable,
    skills: AlchemySkills,
) -> BookRow {
    let Entry::Own(Own::Alchemy {
        formula,
        name,
        favourite,
    }) = entry
    else {
        return BookRow::default();
    };
    let planned = planned(formula, &table.0, skills);
    let warning =
        (planned.is_none()).then(|| "The rules no longer allow this as written.".to_owned());
    BookRow {
        picture: keep_picture(known, at, planned.as_ref()),
        name: name.clone(),
        about: steps_words(&formula.steps),
        hand: true,
        warning,
        favourite: *favourite,
    }
}

/// "Mortar & Pestle, then Retort" (the game's font has no arrows).
pub(super) fn steps_words(steps: &[FormulaStep]) -> String {
    let names: Vec<&str> = steps.iter().map(|step| step.apparatus().name()).collect();
    names.join(", then ")
}

/// Remove's question about `asking`, if a removal is asked about.
fn question(asking: Option<&Entry>) -> Option<String> {
    let Entry::Own(Own::Alchemy { name, .. }) = asking? else {
        return Some("Remove this formula from your Codex?".to_owned());
    };
    Some(format!(
        "Remove \u{201c}{name}\u{201d} from your Codex? Write it again on the Mix tab to have it back."
    ))
}
