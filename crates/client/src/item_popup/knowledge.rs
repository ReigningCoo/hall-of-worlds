//! Whether the character knows what an item teaches: "Known" or "Not known"
//! in its popup. Only recipe scrolls teach so far (`Sheet::book`); a scroll
//! not known also says how to read it in ("Drop on yourself ...",
//! `inventory`'s clothes panel). A later kind of knowledge (Alchemy formulas,
//! say) is a new `Teaches` with its own check in `known`.

use shared::item::Item;
use shared::lang::{Args, Lang};
use shared::recipe::RecipeForm;
use shared::sheet::Sheet;

use crate::common::written;

/// What an item teaches.
pub(super) enum Teaches<'a> {
    /// A recipe scroll's recipe, read into the recipe book.
    Recipe(&'a RecipeForm),
}

impl<'a> Teaches<'a> {
    /// What `item` teaches, by its top; `None` if nothing.
    pub(super) fn of(item: &'a Item) -> Option<Self> {
        item.top().recipe().map(Teaches::Recipe)
    }

    /// Whether the character already knows it.
    pub(super) fn known(&self, sheet: &Sheet) -> bool {
        match self {
            Teaches::Recipe(form) => sheet.book.knows(form),
        }
    }

    /// How to learn it, said when not known (an id in `item.ftl`).
    fn how_to_learn(&self) -> Option<&'static str> {
        match self {
            Teaches::Recipe(_) => Some("recipe-drop-on-self"),
        }
    }
}

/// The popup's lines for what `item` teaches: "Known", or "Not known" and how
/// to learn it. None for an item that teaches nothing.
pub(super) fn knowledge_lines(item: &Item, sheet: &Sheet, lang: &Lang) -> Vec<String> {
    let Some(teaches) = Teaches::of(item) else {
        return Vec::new();
    };
    let say = |id: &str| written(lang.render(id, &Args::new()));
    if teaches.known(sheet) {
        return vec![say("knowledge-known")];
    }
    let mut lines = vec![say("knowledge-not-known")];
    lines.extend(teaches.how_to_learn().map(say));
    lines
}

#[cfg(test)]
mod tests;
