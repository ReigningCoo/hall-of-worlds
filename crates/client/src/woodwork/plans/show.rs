//! Showing the Plans tab: the book's form put in the panel's `book_page`,
//! which page is shown, the writer (`craft_panel::show_draft_writer`), the
//! question while a removal is asked about, and the list again whenever the
//! book, the Woodwork skill or whether a run is under way changes
//! (`craft_panel::draft_row`); Use greyed while a run is under way.

use bevy::prelude::*;
use shared::herb::{skill_percent, skill_value};
use shared::recipe::{Craft, Entry, Own};
use shared::woodwork::{OPTIONS, WOODWORK};

use super::super::bench::Bench;
use super::markup::PLANS_BOOK;
use super::{FORM, Plans, PlansPage, TABS, kinds};
use crate::character::CharacterSheet;
use crate::common::{KnownItems, Wording};
use crate::craft_panel::{
    BookRow, draft_entries, draft_row, show_asking, show_book, show_draft_writer, show_tab,
};
use crate::dom::{Dom, document_in};
use crate::inventory::Carried;
use crate::widgets::UiId;

/// Puts the book's form in each new Woodwork panel's `book_page`.
pub(in crate::woodwork) fn spawn_book(
    pages: Query<Entity, Added<PlansPage>>,
    mut plans: ResMut<Plans>,
    mut commands: Commands,
) {
    for page in &pages {
        plans.book = Some(commands.spawn(document_in(&PLANS_BOOK, page)).id());
    }
}

#[allow(clippy::too_many_arguments)]
pub(in crate::woodwork) fn show_plans(
    bench: Res<Bench>,
    mut plans: ResMut<Plans>,
    (sheet, carried, wording): (Res<CharacterSheet>, Res<Carried>, Res<Wording>),
    mut known: ResMut<KnownItems>,
    built: Query<&UiId, Added<UiId>>,
    entities: Query<()>,
    mut dom: Dom,
) {
    let Some(document) = bench.document else {
        return;
    };
    if plans.document != Some(document) {
        // A panel just opened: on its Woodwork tab, the list drawn afresh.
        plans.document = Some(document);
        plans.tab = 0;
        plans.asking = None;
        plans.drawn_for = None;
        plans.listed.clear();
    }
    if plans.is_changed() {
        show_tab(&mut dom, "woodwork", TABS, plans.tab);
        show_asking(&mut dom, FORM, question(plans.asking.as_ref()).as_deref());
    }
    let Some(book_form) = plans.book.filter(|book| entities.contains(*book)) else {
        return;
    };
    // Once the book's markup is built, the writer is shown on it afresh:
    // dropdowns given options before then lose them.
    let kind_box = UiId::new(FORM, "draft_kind");
    if built.iter().any(|id| *id == kind_box) {
        plans.writer.forget_shown();
        dom.set_text(&format!("{FORM}/draft_heading"), "Write a plan");
        let plans = &mut *plans;
        show_draft_writer(&mut dom, FORM, &mut plans.writer, &kinds());
    }
    // Drawn already, and nothing the list goes by has changed since.
    let drawn = (plans.drawn_for).is_some_and(|(form, ..)| form == book_form);
    let changed = plans.is_changed() || bench.is_changed() || sheet.is_changed();
    if drawn && !changed {
        return;
    }
    let percent = skill_percent(skill_value(&sheet.0.skills, WOODWORK));
    let book = draft_entries(&sheet.0.book, Craft::Woodwork);
    let now = Some((book_form, percent, bench.is_running()));
    if plans.listed == book && plans.drawn_for == now {
        return;
    }
    plans.drawn_for = now;
    let wearer = carried.0.creature;
    let rows: Vec<BookRow> = (book.iter().enumerate())
        .map(|(at, entry)| {
            let skill = (&OPTIONS, "Woodwork", percent);
            draft_row(&mut known, (at, entry), skill, (wearer, &wording.0))
        })
        .collect();
    show_book(&mut dom, FORM, &rows);
    for at in 0..rows.len() {
        let using = format!("{FORM}/load.{at}");
        dom.set_flag(&using, "disabled", bench.is_running());
    }
    plans.listed = book;
}

/// Remove's question about `asking`, if a removal is asked about.
fn question(asking: Option<&Entry>) -> Option<String> {
    let Entry::Own(Own::Draft { name, .. }) = asking? else {
        return Some("Remove this plan?".to_owned());
    };
    Some(format!(
        "Remove \u{201c}{name}\u{201d} from your plans? Write it again above to have it back."
    ))
}
