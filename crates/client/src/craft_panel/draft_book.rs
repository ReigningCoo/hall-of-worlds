//! A designs tab's list (crafting foundations PR 3): the drafts written for
//! one craft (`recipe::Own::Draft`), favourites first, each a row
//! (`craft_book!`'s): a picture of what it makes (rolled at Common from a
//! fixed seed, kept in `common::KnownItems` under a stand-in id), its name
//! in ink, the options it asks for, and the beyond-skill note when the
//! crafter's skill falls short of its steps (shown, never locked: owner,
//! skill counts on use).

use shared::craft::{Draft, OptionTable, steps_allowed};
use shared::creature::CreatureKind;
use shared::id::{Id, stand_ins};
use shared::item::{Item, Quality};
use shared::item_form::{ItemOrder, try_make_item};
use shared::lang::{Args, Lang};
use shared::recipe::{Craft, Entry, Own, RecipeBook};
use shared::rng::Seed;

use super::BookRow;
use super::option_value::{FIELDS, asked, words};
use crate::common::KnownItems;

/// What tells the designs tabs' stand-in ids from others' (`Id::stand_in`).
const DRAFT_MARK: u64 = 0xD4AF << 48;

/// The drafts written for `craft`, favourites first, as the tab lists them.
pub fn draft_entries(book: &RecipeBook, craft: Craft) -> Vec<Entry> {
    let ours =
        |entry: &&Entry| matches!(entry, Entry::Own(Own::Draft { craft: c, .. }) if *c == craft);
    book.listed().filter(ours).cloned().collect()
}

/// Row `at` of a designs tab: `entry` (one of `draft_entries`) for a
/// crafter of `wearer` with `skill_percent` in the craft (`skill` its name,
/// for the note), its steps counted by the craft's `table`.
pub fn draft_row(
    known: &mut KnownItems,
    (at, entry): (usize, &Entry),
    (table, skill, skill_percent): (&OptionTable, &str, u32),
    (wearer, lang): (CreatureKind, &Lang),
) -> BookRow {
    let Entry::Own(Own::Draft {
        draft,
        name,
        favourite,
        ..
    }) = entry
    else {
        return BookRow::default();
    };
    let picture = draft_item(draft, wearer, Id::stand_in(DRAFT_MARK | at as u64));
    let for_picture = picture.map_or(String::new(), |item| {
        let id = item.id;
        known.keep(id, item);
        id.to_string()
    });
    BookRow {
        picture: for_picture,
        name: name.clone(),
        about: draft_about(draft),
        hand: true,
        warning: beyond_words(draft, table, (skill, skill_percent), lang),
        favourite: *favourite,
    }
}

/// What `draft` makes at Common, as its picture shows it, rolled from a
/// seed of the draft alone so it stays the same; `None` if the rolls
/// refuse what it asks.
pub fn draft_item(draft: &Draft, wearer: CreatureKind, id: Id) -> Option<Item> {
    let order = ItemOrder {
        size: draft.size,
        request: draft.request,
        ..ItemOrder::plain(draft.kind, Quality::Common)
    };
    let seed = Seed::new(0).derive("draft").derive(&format!("{draft:?}"));
    try_make_item(&order, wearer, id, seed, None, &mut stand_ins()).ok()
}

/// "Longsword: Iron, 3+ cells long" or "Longsword, all rolled".
pub fn draft_about(draft: &Draft) -> String {
    let asked: Vec<String> = (FIELDS.into_iter())
        .filter_map(|field| asked(&draft.request, field))
        .map(words)
        .chain(draft.size.map(|size| size.name().to_owned()))
        .collect();
    let kind = draft.kind.def().name;
    match asked.is_empty() {
        true => format!("{kind}, all rolled"),
        false => format!("{kind}: {}", asked.join(", ")),
    }
}

/// "2 steps beyond your Smithing skill: a 25% chance.", or `None` when it
/// is certain (`Draft::beyond_skill`).
pub fn beyond_words(
    draft: &Draft,
    table: &OptionTable,
    (skill, percent): (&str, u32),
    lang: &Lang,
) -> Option<String> {
    if !draft.beyond_skill(table, percent) {
        return None;
    }
    let over = (draft.steps(table)).saturating_sub(steps_allowed(percent.min(100)));
    let args = Args::new()
        .count("over", i64::from(over.max(1)))
        .count("chance", i64::from(draft.chance(table, percent) / 100))
        .text("skill", skill);
    Some(
        lang.render("draft-beyond", &args)
            .unwrap_or_else(|error| error.text),
    )
}

#[cfg(test)]
mod tests;
