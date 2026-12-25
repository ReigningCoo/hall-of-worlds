//! Naming the item in writing under the pointer, as for items anywhere; a kind
//! of item by its kind's name ("Carrot", "Any egg"), a fungus's
//! as far as the character knows it.

use bevy::prelude::*;
use bevy::text::TextLayoutInfo;
use bevy::ui::UiGlobalTransform;

use super::inline::{Inline, InlineItem};
use crate::character::CharacterSheet;
use crate::common::{KnownItem, KnownItems, Wording, WritingItemPointed, kind_name};
use crate::dom::Hit;
use crate::widgets::item::TOOLTIP_OFFSET;
use crate::widgets::{ItemTip, ItemTooltip, Pointed, PointedItem};

/// What is said of an item in writing not known yet.
fn tip(known: Option<&KnownItem>, at: Vec2) -> ItemTip {
    let words = match known {
        Some(KnownItem::Unknown(_)) => "Unknown item",
        _ => "Finding out what this is",
    };
    named(words.to_owned(), at)
}

/// A tip of these words.
fn named(words: String, at: Vec2) -> ItemTip {
    ItemTip {
        words,
        quality: None,
        set: false,
        at: at + TOOLTIP_OFFSET,
    }
}

/// Points at the item under the pointer in the writing in front there
/// (`dom::Hit`'s target), if any, for its popup and the menu of choices
/// (`common::WritingItemPointed`); one not known yet is named by a tooltip
/// saying so.
pub(in crate::widgets) fn name_inline_items(
    hit: Res<Hit>,
    layouts: Query<(&TextLayoutInfo, &ComputedNode, &UiGlobalTransform)>,
    items: Query<&InlineItem>,
    (known, sheet, wording): (Res<KnownItems>, Res<CharacterSheet>, Res<Wording>),
    mut tooltip: ResMut<ItemTooltip>,
    mut pointed: ResMut<PointedItem>,
    mut for_menu: ResMut<WritingItemPointed>,
) {
    if for_menu.0.is_some() {
        for_menu.0 = None;
    }
    let free = tooltip.0.is_none() && pointed.0.is_none();
    let Some(at) = hit.at.filter(|_| free) else {
        return;
    };
    let Some((layout, node, transform)) = hit.target.and_then(|front| layouts.get(front).ok())
    else {
        return;
    };
    // In the layout's own pixels, from the node's top left.
    let corner = transform.translation - node.size() / 2.0;
    let inside = at / node.inverse_scale_factor - corner;
    let under = layout
        .inline_boxes
        .iter()
        .find(|(_, _, rect)| rect.contains(inside))
        .and_then(|(item, ..)| items.get(*item).ok());
    let Some(item) = under else {
        return;
    };
    let id = match &item.what {
        Inline::Item(id) => *id,
        Inline::Kind { kind, .. } => {
            let name = kind_name(kind, &sheet.0.fungi, &wording.0);
            tooltip.0 = Some(named(name, at));
            return;
        }
    };
    match known.get(id) {
        Some(KnownItem::Found(item, _)) => {
            for_menu.0 = Some((**item).clone());
            let (item, notes) = ((**item).clone(), String::new());
            pointed.0 = Some(Pointed { item, notes, at });
        }
        other => tooltip.0 = Some(tip(other, at)),
    }
}
