//! Showing the Templates tab: the book's form put in the panel's
//! `book_page`, which page is shown, the writer
//! (`craft_panel::show_draft_writer`), the question while a removal is asked
//! about, and the list again whenever the book, Leatherwork or whether a
//! run is under way changes (`craft_panel::draft_row`, each template's note
//! by Leatherwork); Use greyed while a run is under way.

use bevy::prelude::*;
use shared::herb::{skill_percent, skill_value};
use shared::leatherwork::{LEATHERWORK, OPTIONS};
use shared::recipe::{Craft, Entry, Own};
use shared::skill::{SkillId, Skills};

use super::super::bench::Bench;
use super::markup::TEMPLATES_BOOK;
use super::{FORM, TABS, Templates, TemplatesPage, kinds};
use crate::character::CharacterSheet;
use crate::common::{KnownItems, Wording};
use crate::craft_panel::{
    BookRow, draft_entries, draft_row, show_asking, show_book, show_draft_writer, show_tab,
};
use crate::dom::{Dom, document_in};
use crate::inventory::Carried;
use crate::widgets::UiId;

/// Puts the book's form in each new Leatherwork panel's `book_page`.
pub(in crate::leatherwork) fn spawn_book(
    pages: Query<Entity, Added<TemplatesPage>>,
    mut templates: ResMut<Templates>,
    mut commands: Commands,
) {
    for page in &pages {
        templates.book = Some(commands.spawn(document_in(&TEMPLATES_BOOK, page)).id());
    }
}

/// A sub-skill's name and percent.
fn skill_of(skills: &Skills, path: &'static str) -> (&'static str, u32) {
    let name = SkillId::find(path).map_or("Leatherwork", SkillId::name);
    (name, skill_percent(skill_value(skills, path)))
}

#[allow(clippy::too_many_arguments)]
pub(in crate::leatherwork) fn show_templates(
    bench: Res<Bench>,
    mut templates: ResMut<Templates>,
    (sheet, carried, wording): (Res<CharacterSheet>, Res<Carried>, Res<Wording>),
    mut known: ResMut<KnownItems>,
    built: Query<&UiId, Added<UiId>>,
    entities: Query<()>,
    mut dom: Dom,
) {
    let Some(document) = bench.document else {
        return;
    };
    if templates.document != Some(document) {
        // A panel just opened: on its Work tab, the list drawn afresh.
        templates.document = Some(document);
        templates.tab = 0;
        templates.asking = None;
        templates.drawn_for = None;
        templates.listed.clear();
    }
    if templates.is_changed() {
        show_tab(&mut dom, "leatherwork", TABS, templates.tab);
        show_asking(
            &mut dom,
            FORM,
            question(templates.asking.as_ref()).as_deref(),
        );
    }
    let Some(book_form) = templates.book.filter(|book| entities.contains(*book)) else {
        return;
    };
    // Once the book's markup is built, the writer is shown on it afresh:
    // dropdowns given options before then lose them.
    let kind_box = UiId::new(FORM, "draft_kind");
    if built.iter().any(|id| *id == kind_box) {
        templates.writer.forget_shown();
        dom.set_text(&format!("{FORM}/draft_heading"), "Write a template");
        let templates = &mut *templates;
        show_draft_writer(&mut dom, FORM, &mut templates.writer, &kinds());
    }
    // Drawn already, and nothing the list goes by has changed since.
    let drawn = (templates.drawn_for).is_some_and(|(form, ..)| form == book_form);
    let changed = templates.is_changed() || bench.is_changed() || sheet.is_changed();
    if drawn && !changed {
        return;
    }
    let skills = &sheet.0.skills;
    let (name, percent) = skill_of(skills, LEATHERWORK);
    let book = draft_entries(&sheet.0.book, Craft::Leatherwork);
    let now = Some((book_form, percent, bench.is_running()));
    if templates.listed == book && templates.drawn_for == now {
        return;
    }
    templates.drawn_for = now;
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
    templates.listed = book;
}

/// Remove's question about `asking`, if a removal is asked about.
fn question(asking: Option<&Entry>) -> Option<String> {
    let Entry::Own(Own::Draft { name, .. }) = asking? else {
        return Some("Remove this template?".to_owned());
    };
    Some(format!(
        "Remove \u{201c}{name}\u{201d} from your templates? Write it again above to have it back."
    ))
}
