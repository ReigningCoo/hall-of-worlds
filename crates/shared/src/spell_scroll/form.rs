//! `ItemKind::SpellScroll` with a `SpellScrollForm`: the design it holds.
//! One cell, no quality, counted: a stack keys on its design alone, so a
//! scroll carries no name of its own and is called by the automatic one.

use std::cell::RefCell;

use serde::{Deserialize, Serialize};

use crate::id::Id;
use crate::item::{Item, ItemKind, MadeAt, Shape};
use crate::item_form::ItemForm;
use crate::lang::{Lang, Language};
use crate::spell::{Spell, auto_name};

/// What one scroll weighs, in grams: a rolled sheet of parchment.
pub const SCROLL_GRAMS: u32 = 20;

/// What a spell scroll holds: one spell's design.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SpellScrollForm {
    pub spell: Spell,
}

thread_local! {
    /// English words for scrolls' names, made once a thread: item names are
    /// English everywhere else too.
    static ENGLISH: RefCell<Option<Lang>> = const { RefCell::new(None) };
}

impl SpellScrollForm {
    /// What it is called: "Scroll of Healing Missile", by the spell's
    /// automatic name.
    pub fn name(&self) -> String {
        ENGLISH.with(|lang| {
            let mut lang = lang.borrow_mut();
            let lang = lang.get_or_insert_with(|| Lang::new(Language::English));
            format!("Scroll of {}", auto_name(&self.spell, lang))
        })
    }

    /// The cells one takes up.
    pub fn shape(&self) -> Shape {
        Shape::rectangle(1, 1)
    }
}

/// `count` scrolls of `form`, as one new item with id `id`: never magical,
/// blessed or cursed, and without quality.
pub fn new_item(form: SpellScrollForm, count: u32, id: Id, made_at: Option<MadeAt>) -> Item {
    let mut item = Item::new(id, ItemKind::SpellScroll);
    item.count = count.max(1);
    item.made_at = made_at;
    item.form = Some(ItemForm::SpellScroll(form));
    item
}

impl Item {
    /// The spell it holds, if it is a spell scroll.
    pub fn spell_scroll(&self) -> Option<&SpellScrollForm> {
        match &self.form {
            Some(ItemForm::SpellScroll(scroll)) => Some(scroll),
            _ => None,
        }
    }
}
