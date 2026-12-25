//! What is typed on a phone's own keyboard, or in the browser's hidden input.
//! Those hold the whole of a box's writing and give all of it back
//! (`soft_keyboard::typed`). What they give back is only typing if they were
//! told what the box says first: otherwise it is an older box's writing. Only
//! what changed is put in the box, as a real keyboard's typing is.

use bevy::prelude::*;

use super::allowed;
use super::edit::Edited;
use super::keys::Rules;
use crate::widgets::soft_keyboard;

/// What the hidden input was last told, and of which box.
#[derive(Default)]
pub(in crate::widgets) struct Told {
    entity: Option<Entity>,
    edited: Edited,
}

impl Told {
    /// No box has the keyboard: the next to get it tells the input afresh,
    /// even if it is the same one.
    pub(super) fn forget(&mut self) {
        self.entity = None;
    }

    /// Puts what has been typed there into the box. `typed` gives the whole
    /// writing and where its caret is, in characters, if it isn't what the box
    /// says; it is only asked once the input knows what the box says.
    pub(super) fn take(
        &mut self,
        entity: Entity,
        edited: &mut Edited,
        rules: Rules,
        typed: impl FnOnce(&str) -> Option<(String, usize)>,
    ) {
        if rules.read_only || self.entity != Some(entity) || self.edited.text != edited.text {
            return;
        }
        let Some((typed, caret)) = typed(&edited.text) else {
            return;
        };
        *edited = after_typing(edited, &typed, caret, rules);
        if edited.text != typed {
            // What the box didn't keep is put right there too.
            self.forget();
        }
    }

    /// Tells the input what the box says, if it doesn't know.
    pub(super) fn tell(&mut self, entity: Entity, edited: &Edited) {
        if self.entity == Some(entity) && self.edited == *edited {
            return;
        }
        let chars = |place| edited.text[..edited.byte(place)].chars().count();
        soft_keyboard::show_text(&edited.text, chars(edited.anchor), chars(edited.caret));
        *self = Self {
            entity: Some(entity),
            edited: edited.clone(),
        };
    }
}

/// How many characters these start with in common, up to `most`.
fn in_common<'a>(
    a: impl Iterator<Item = &'a char>,
    b: impl Iterator<Item = &'a char>,
    most: usize,
) -> usize {
    a.zip(b).take(most).take_while(|(a, b)| a == b).count()
}

/// What a box saying `before` says once `typed` has come back with its caret
/// after `caret` characters. An item is never left in pieces: taking out some
/// of it takes it all, and nothing is written into the middle of one.
fn after_typing(before: &Edited, typed: &str, caret: usize, rules: Rules) -> Edited {
    let old: Vec<char> = before.text.chars().collect();
    let new: Vec<char> = typed.chars().collect();
    // What was typed ends at the caret, so what follows it is as it was. (In
    // "aa", only the caret says which was typed.)
    let most = old.len().min(new.len().saturating_sub(caret));
    let after = in_common(old.iter().rev(), new.iter().rev(), most);
    let most = old.len().min(new.len()) - after;
    let same = in_common(old.iter(), new.iter(), most);
    let inserted: String = new[same..new.len() - after].iter().collect();
    let bytes = |chars: &[char]| chars.iter().map(|c| c.len_utf8()).sum::<usize>();
    let (from, to) = (bytes(&old[..same]), bytes(&old[..old.len() - after]));

    let (start, end) = whole_items(before, from, to);
    // An item written over another begins and ends as it does. (Only with
    // something replaced: typing inside an item goes after it, so `start` is
    // then past `from`.)
    let over = (before.items && !inserted.is_empty() && from < to).then(|| {
        let text = &before.text;
        format!("{}{inserted}{}", &text[start..from], &text[to..end])
    });
    let whole = over.filter(|over| shared::item_text::token_at(over).is_some());
    let inserted = whole.unwrap_or(inserted);

    let mut edited = before.clone();
    edited.anchor = edited.place_of_byte(start);
    edited.caret = edited.place_of_byte(end);
    edited.insert(&allowed(&inserted, rules.digits_only, rules.multiline));
    if edited.text == typed {
        let byte = typed.char_indices().nth(caret);
        edited.caret = edited.place_of_byte(byte.map_or(typed.len(), |(at, _)| at));
        edited.anchor = edited.caret;
    }
    edited
}

/// The bytes from `from` to `to`, stretched over the whole of any item they
/// start or end inside. With nothing between them, the place after that item.
fn whole_items(edited: &Edited, from: usize, to: usize) -> (usize, usize) {
    let units = edited.units();
    let around = |byte: usize| {
        let mut items = units.iter().filter(|unit| unit.token);
        items.find(|unit| unit.start < byte && byte < unit.end)
    };
    let end = around(to).map_or(to, |item| item.end);
    if from == to {
        return (end, end);
    }
    (around(from).map_or(from, |item| item.start), end)
}

#[cfg(test)]
mod tests;
