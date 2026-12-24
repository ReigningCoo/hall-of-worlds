//! Saying so when something held or worn breaks: it does nothing from then on
//! until it is repaired.

use std::collections::HashSet;

use bevy::prelude::*;
use shared::id::Id;

use super::Notify;
use crate::character::CharacterSheet;
use crate::common::{Wording, item_name};
use crate::inventory::Carried;

/// Compares what is worn with how it was last: `whole` is what was worn and
/// not broken then.
pub(super) fn tell_broken(
    carried: Res<Carried>,
    (sheet, wording): (Res<CharacterSheet>, Res<Wording>),
    mut whole: Local<HashSet<Id>>,
    mut notify: MessageWriter<Notify>,
) {
    if !carried.is_changed() {
        return;
    }
    let (broken, sound): (Vec<_>, Vec<_>) =
        (carried.0.worn.iter()).partition(|item| item.condition.is_broken());
    for item in broken.into_iter().filter(|item| whole.contains(&item.id)) {
        let name = item_name(item, &sheet.0.fungi, &wording.0);
        notify.write(Notify(format!("Broken: {name}")));
    }
    *whole = sound.into_iter().map(|item| item.id).collect();
}

#[cfg(test)]
mod tests;
