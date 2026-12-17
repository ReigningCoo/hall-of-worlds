//! Examine on an item in the menu of choices (FAB menu on items PR 1):
//! its popup opens at once where the menu was (`common::ExamineItem`), and
//! stays locked open, as if its padlock had been pressed.

use bevy::prelude::*;
use shared::id::Id;

use super::open::{ItemPopups, box_id};
use crate::common::ExamineItem;
use crate::dom::{HeldObject, Popup};
use crate::widgets::{Pointed, PointedItem, UiId};

/// Says the item examined is pointed at, ahead of anything else, and that
/// its popup opens without waiting and is to be locked. Before
/// `follow_pointed`.
pub(super) fn examine_items(
    mut asked: MessageReader<ExamineItem>,
    held: Res<HeldObject>,
    mut pointed: ResMut<PointedItem>,
    mut popups: ResMut<ItemPopups>,
) {
    let Some(ExamineItem(item, at)) = asked.read().last() else {
        return;
    };
    if held.thing().is_some() {
        return;
    }
    popups.examined.push(item.id);
    pointed.0 = Some(Pointed {
        item: item.clone(),
        notes: String::new(),
        at: *at,
    });
}

/// Locks the popups of items examined once they are built; forgets any
/// whose popup isn't open.
pub(super) fn lock_examined(mut popups: ResMut<ItemPopups>, mut boxes: Query<(&mut Popup, &UiId)>) {
    if popups.examined.is_empty() {
        return;
    }
    let mut examined: Vec<Id> = std::mem::take(&mut popups.examined);
    examined.retain(|&of| {
        if !popups.open.iter().any(|open| open.of == of) {
            return false;
        }
        let id = box_id(of);
        match boxes.iter_mut().find(|(_, at)| **at == id) {
            Some((mut popup, _)) => {
                popup.locked = true;
                false
            }
            // Not built yet.
            None => true,
        }
    });
    popups.examined = examined;
}
