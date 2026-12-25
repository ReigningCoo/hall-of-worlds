//! Showing the Designs tab: the book's form put in the panel's
//! `book_page`, which page is shown, the writer
//! (`craft_panel::show_draft_writer`), the question while a removal is asked
//! about, and the list again whenever the book, Tailoring or whether a
//! run is under way changes (`craft_panel::draft_row`, each design's note
//! by Tailoring); Use greyed while a run is under way.

use bevy::prelude::*;
use shared::herb::{skill_percent, skill_value};
use shared::recipe::{Craft, Entry, Own};
use shared::skill::{SkillId, Skills};
use shared::tailoring::{OPTIONS, TAILORING};

use super::super::bench::Bench;
use super::markup::DESIGNS_BOOK;
use super::{Designs, DesignsPage, FORM, TABS, kinds};
use crate::character::CharacterSheet;
use crate::common::{KnownItems, Wording};
use crate::craft_panel::{
    BookRow, draft_entries, draft_row, show_asking, show_book, show_draft_writer, show_tab,
};
use crate::dom::{Dom, document_in};
use crate::inventory::Carried;
use crate::widgets::UiId;

/// Puts the book's form in each new Tailoring panel's `book_page`.
pub(in crate::tailoring) fn spawn_book(
    pages: Query<Entity, Added<DesignsPage>>,
    mut designs: ResMut<Designs>,
    mut commands: Commands,
) {
    for page in &pages {
        designs.book = Some(commands.spawn(document_in(&DESIGNS_BOOK, page)).id());
    }
}

/// A sub-skill's name and percent.
fn skill_of(skills: &Skills, path: &'static str) -> (&'static str, u32) {
    let name = SkillId::find(path).map_or("Tailoring", SkillId::name);
    (name, skill_percent(skill_value(skills, path)))
}

#[allow(clippy::too_many_arguments)]
pub(in crate::tailoring) fn show_designs(
    bench: Res<Bench>,
    mut designs: ResMut<Designs>,
    (sheet, carried, wording): (Res<CharacterSheet>, Res<Carried>, Res<Wording>),
    mut known: ResMut<KnownItems>,
    built: Query<&UiId, Added<UiId>>,
    entities: Query<()>,
    mut dom: Dom,
) {
    let Some(document) = bench.document else {
        return;
    };
    if designs.document != Some(document) {
        // A panel just opened: on its Tailoring tab, the list drawn afresh.
        designs.document = Some(document);
        designs.tab = 0;
        designs.asking = None;
        designs.drawn_for = None;
        designs.listed.clear();
    }
    if designs.is_changed() {
        show_tab(&mut dom, "tailoring", TABS, designs.tab);
        show_asking(&mut dom, FORM, question(designs.asking.as_ref()).as_deref());
    }
    let Some(book_form) = designs.book.filter(|book| entities.contains(*book)) else {
        return;
    };
    // Once the book's markup is built, the writer is shown on it afresh:
    // dropdowns given options before then lose them.
    let kind_box = UiId::new(FORM, "draft_kind");
    if built.iter().any(|id| *id == kind_box) {
        designs.writer.forget_shown();
        dom.set_text(&format!("{FORM}/draft_heading"), "Write a design");
        let designs = &mut *designs;
        show_draft_writer(&mut dom, FORM, &mut designs.writer, &kinds());
    }
    // Drawn already, and nothing the list goes by has changed since.
    let drawn = (designs.drawn_for).is_some_and(|(form, ..)| form == book_form);
    let changed = designs.is_changed() || bench.is_changed() || sheet.is_changed();
    if drawn && !changed {
        return;
    }
    let skills = &sheet.0.skills;
    let (name, percent) = skill_of(skills, TAILORING);
    let book = draft_entries(&sheet.0.book, Craft::Tailoring);
    let now = Some((book_form, percent, bench.is_running()));
    if designs.listed == book && designs.drawn_for == now {
        return;
    }
    designs.drawn_for = now;
    let wearer = carried.0.creature;
    let rows: Vec<BookRow> = (book.iter().enumerate())
        .map(|(at, entry)| {
            let skill = (&OPTIONS, name, percent);
            draft_row(&mut known, (at, entry), skill, (wearer, &wording.0))
        })
        .collect();
    show_book(&mut dom, FORM, &rows);
    for at in 0..rows.len() {
        let using = format!("{FORM}/load.{at}");
        dom.set_flag(&using, "disabled", bench.is_running());
    }
    designs.listed = book;
}

/// Remove's question about `asking`, if a removal is asked about.
fn question(asking: Option<&Entry>) -> Option<String> {
    let Entry::Own(Own::Draft { name, .. }) = asking? else {
        return Some("Remove this design?".to_owned());
    };
    Some(format!(
        "Remove \u{201c}{name}\u{201d} from your designs? Write it again above to have it back."
    ))
}
