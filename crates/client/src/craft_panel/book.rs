//! A book tab's list (`craft_book!`): a row for each thing kept, its
//! picture (with the popup resting on it opens), its name (in ink when the
//! player's own) and a line about it, perhaps a warning, the favourite star,
//! perhaps an open button (Read), the load button (Edit, Make) and Remove,
//! which asks first; favourites at the top.

use crate::dom::{Dom, UiEvent, UiValue};

/// One row of a book tab.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BookRow {
    /// The name the picture's `object` shows (`for`), as its owner told
    /// `dom` (`KnownAbilities`, `KnownItems`).
    pub picture: String,
    pub name: String,
    /// What it costs or is made of, in small faint words.
    pub about: String,
    /// The name written in ink, by hand: the player's own (a recipe).
    pub hand: bool,
    /// A line in the warning's colour under it (beyond the skill).
    pub warning: Option<String>,
    pub favourite: bool,
}

/// What the player did on a book tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BookPress {
    /// The star on this row: a favourite, or not any more.
    Favourite(usize),
    /// The open button on this row (Read), where the tab has one.
    Open(usize),
    /// The load button on this row (Edit, Make).
    Load(usize),
    /// Remove on this row: its question is to be asked.
    Remove(usize),
    /// Remove in the question.
    ReallyRemove,
    /// Keep in the question, or a press outside it.
    Keep,
}

/// Draws the list of the book tab in `form` afresh, the rows in the order
/// given: favourites first (the spellbook's own order).
pub fn show_book(dom: &mut Dom, form: &str, rows: &[BookRow]) {
    let list = format!("{form}/book");
    dom.empty(&list);
    dom.set_flag(&format!("{form}/book_empty"), "hidden", !rows.is_empty());
    dom.set_flag(&format!("{form}/book_scroll"), "hidden", rows.is_empty());
    for (at, row) in rows.iter().enumerate() {
        dom.copy_template(&format!("{form}/book_row"), &list, at);
        let id = |name: &str| format!("{form}/{name}.{at}");
        dom.set(&id("picture"), "for", &row.picture);
        dom.set_flag(&id("name"), "hidden", row.hand);
        dom.set_flag(&id("hand"), "hidden", !row.hand);
        dom.set_text(
            &id(if row.hand { "hand" } else { "name" }),
            row.name.clone(),
        );
        dom.set_text(&id("about"), row.about.clone());
        dom.set_flag(&id("warning"), "hidden", row.warning.is_none());
        dom.set_text(&id("warning"), row.warning.clone().unwrap_or_default());
        dom.set_flag(&id("favourite"), "selected", row.favourite);
        let tip = match row.favourite {
            true => "A favourite: click to unmark",
            false => "Mark as a favourite",
        };
        dom.set(&id("favourite"), "title", tip);
    }
}

/// Remove's question, up with these words, or down with none.
pub fn show_asking(dom: &mut Dom, form: &str, question: Option<&str>) {
    dom.set_flag(&format!("{form}/asking"), "hidden", question.is_none());
    if let Some(question) = question {
        dom.set_text(&format!("{form}/question"), question.to_owned());
    }
}

/// What this event did on the book tab in `form`, if anything.
pub fn book_press(event: &UiEvent, form: &str) -> Option<BookPress> {
    let (of, name) = event.id.parts();
    if of != form {
        return None;
    }
    let row = event.id.index();
    match (name, &event.value, row) {
        ("favourite", UiValue::Pressed, Some(at)) => Some(BookPress::Favourite(at)),
        ("open", UiValue::Pressed, Some(at)) => Some(BookPress::Open(at)),
        ("load", UiValue::Pressed, Some(at)) => Some(BookPress::Load(at)),
        ("remove", UiValue::Pressed, Some(at)) => Some(BookPress::Remove(at)),
        ("really_remove", UiValue::Pressed, _) => Some(BookPress::ReallyRemove),
        ("keep", UiValue::Pressed, _) | ("asking", UiValue::Dismissed, _) => Some(BookPress::Keep),
        _ => None,
    }
}
