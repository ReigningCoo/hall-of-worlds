//! Whether the character knows what an item teaches: "Known" or "Not known"
//! in its popup: recipe scrolls (`Sheet::book`) and spell scrolls
//! (`Sheet::spellbook`, with the spell's steps as its popup has them); a scroll
//! not known also says how to read it in ("Drop on yourself ...",
//! `inventory`'s clothes panel). A later kind of knowledge (Alchemy formulas,
//! say) is a new `Teaches` with its own check in `known`.

use shared::item::Item;
use shared::lang::{Args, Lang};
use shared::recipe::RecipeForm;
use shared::sheet::Sheet;
use shared::spell::tip_lines;
use shared::spell_scroll::SpellScrollForm;

use crate::common::written;

/// What an item teaches.
pub(super) enum Teaches<'a> {
    /// A recipe scroll's recipe, read into the recipe book.
    Recipe(&'a RecipeForm),
    /// A spell scroll's spell, learnt into the spellbook.
    Spell(&'a SpellScrollForm),
}

impl<'a> Teaches<'a> {
    /// What `item` teaches, by its top; `None` if nothing.
    pub(super) fn of(item: &'a Item) -> Option<Self> {
        let top = item.top();
        (top.recipe().map(Teaches::Recipe)).or_else(|| top.spell_scroll().map(Teaches::Spell))
    }

    /// Whether the character already knows it.
    pub(super) fn known(&self, sheet: &Sheet) -> bool {
        match self {
            Teaches::Recipe(form) => sheet.book.knows(form),
            Teaches::Spell(form) => sheet.spellbook.knows(&form.spell),
        }
    }

    /// How to learn it, said when not known (an id in `item.ftl`).
    fn how_to_learn(&self) -> Option<&'static str> {
        match self {
            Teaches::Recipe(_) => Some("recipe-drop-on-self"),
            Teaches::Spell(_) => Some("spell-scroll-drop-on-self"),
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
    let mut lines = match teaches.known(sheet) {
        true => vec![say("knowledge-known")],
        false => {
            let lines = [
                Some(say("knowledge-not-known")),
                teaches.how_to_learn().map(say),
            ];
            lines.into_iter().flatten().collect()
        }
    };
    // A spell's steps, with numbers for the reader now (as its popup's).
    if let Teaches::Spell(form) = &teaches {
        let tip = tip_lines(&form.spell, Some(&sheet.skills), lang);
        lines.extend(tip.into_iter().map(|line| match line.indented {
            true => format!("  {}", line.text),
            false => line.text,
        }));
    }
    lines
}

#[cfg(test)]
mod tests;
