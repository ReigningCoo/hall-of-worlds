//! Showing the Patterns tab: the book's form put in the panel's
//! `book_page`, which page is shown, the writer
//! (`craft_panel::show_draft_writer`), the question while a removal is asked
//! about, and the list again whenever the book, the product sub-skills or
//! whether a run is under way changes (`craft_panel::draft_row`, each
//! pattern's note by its blank's product sub-skill); Use greyed while a run
//! is under way.

use bevy::prelude::*;
use shared::herb::{skill_percent, skill_value};
use shared::recipe::{Craft, Entry, Own};
use shared::skill::{SkillId, Skills};
use shared::smithing::{Blank, OPTIONS, PRODUCTS, SMITHING};

use super::super::bench::Bench;
use super::markup::PATTERNS_BOOK;
use super::{FORM, Patterns, PatternsPage, TABS, kinds};
use crate::character::CharacterSheet;
use crate::common::{KnownItems, Wording};
use crate::craft_panel::{
    BookRow, draft_entries, draft_row, show_asking, show_book, show_draft_writer, show_tab,
};
use crate::dom::{Dom, document_in};
use crate::inventory::Carried;
use crate::widgets::UiId;

/// Puts the book's form in each new Smithing panel's `book_page`.
pub(in crate::smithing) fn spawn_book(
    pages: Query<Entity, Added<PatternsPage>>,
    mut patterns: ResMut<Patterns>,
    mut commands: Commands,
) {
    for page in &pages {
        patterns.book = Some(commands.spawn(document_in(&PATTERNS_BOOK, page)).id());
    }
}

/// A sub-skill's name and percent.
fn skill_of(skills: &Skills, path: &'static str) -> (&'static str, u32) {
    let name = SkillId::find(path).map_or("Smithing", SkillId::name);
    (name, skill_percent(skill_value(skills, path)))
}

#[allow(clippy::too_many_arguments)]
pub(in crate::smithing) fn show_patterns(
    bench: Res<Bench>,
    mut patterns: ResMut<Patterns>,
    (sheet, carried, wording): (Res<CharacterSheet>, Res<Carried>, Res<Wording>),
    mut known: ResMut<KnownItems>,
    built: Query<&UiId, Added<UiId>>,
    entities: Query<()>,
    mut dom: Dom,
) {
    let Some(document) = bench.document else {
        return;
    };
    if patterns.document != Some(document) {
        // A panel just opened: on its Smithing tab, the list drawn afresh.
        patterns.document = Some(document);
        patterns.tab = 0;
        patterns.asking = None;
        patterns.drawn_for = None;
        patterns.listed.clear();
    }
    if patterns.is_changed() {
        show_tab(&mut dom, "smithing", TABS, patterns.tab);
        show_asking(
            &mut dom,
            FORM,
            question(patterns.asking.as_ref()).as_deref(),
        );
    }
    let Some(book_form) = patterns.book.filter(|book| entities.contains(*book)) else {
        return;
    };
    // Once the book's markup is built, the writer is shown on it afresh:
    // dropdowns given options before then lose them.
    let kind_box = UiId::new(FORM, "draft_kind");
    if built.iter().any(|id| *id == kind_box) {
        patterns.writer.forget_shown();
        dom.set_text(&format!("{FORM}/draft_heading"), "Write a pattern");
        let patterns = &mut *patterns;
        show_draft_writer(&mut dom, FORM, &mut patterns.writer, &kinds());
    }
    // Drawn already, and nothing the list goes by has changed since.
    let drawn = (patterns.drawn_for).is_some_and(|(form, ..)| form == book_form);
    let changed = patterns.is_changed() || bench.is_changed() || sheet.is_changed();
    if drawn && !changed {
        return;
    }
    let skills = &sheet.0.skills;
    let percents = PRODUCTS.map(|path| skill_of(skills, path).1);
    let book = draft_entries(&sheet.0.book, Craft::Smithing);
    let now = Some((book_form, percents, bench.is_running()));
    if patterns.listed == book && patterns.drawn_for == now {
        return;
    }
    patterns.drawn_for = now;
    let wearer = carried.0.creature;
    let rows: Vec<BookRow> = (book.iter().enumerate())
        .map(|(at, entry)| {
            let product = match entry {
                Entry::Own(Own::Draft { draft, .. }) => Blank::for_draft(draft),
                _ => None,
            };
            let path = product.map_or(SMITHING, Blank::product_skill);
            let (name, percent) = skill_of(skills, path);
            let skill = (&OPTIONS, name, percent);
            draft_row(&mut known, (at, entry), skill, (wearer, &wording.0))
        })
        .collect();
    show_book(&mut dom, FORM, &rows);
    for at in 0..rows.len() {
        let using = format!("{FORM}/load.{at}");
        dom.set_flag(&using, "disabled", bench.is_running());
    }
    patterns.listed = book;
}

/// Remove's question about `asking`, if a removal is asked about.
fn question(asking: Option<&Entry>) -> Option<String> {
    let Entry::Own(Own::Draft { name, .. }) = asking? else {
        return Some("Remove this pattern?".to_owned());
    };
    Some(format!(
        "Remove \u{201c}{name}\u{201d} from your patterns? Write it again above to have it back."
    ))
}
