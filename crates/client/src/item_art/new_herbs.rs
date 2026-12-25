//! Drawing herbs' pictures again when the server's herbs change: another
//! server's, or another world's, may look different under the same key.

use bevy::prelude::*;
use shared::herb::Herbs;

use super::{ItemPicture, ItemPictures, Look};
use crate::common::HerbTable;

/// Forgets herbs' pictures when the table is another, and gives those on show
/// new ones. (Told the same table again, as on connecting again, it keeps
/// them.)
pub(super) fn follow_herbs(
    table: Res<HerbTable>,
    mut drawn_from: Local<Herbs>,
    mut pictures: ResMut<ItemPictures>,
    mut images: ResMut<Assets<Image>>,
    mut shown: Query<(&ItemPicture, &mut ImageNode)>,
) {
    if !table.is_changed() || *drawn_from == table.0 {
        return;
    }
    drawn_from.clone_from(&table.0);
    pictures.forget_herbs();
    for (picture, mut node) in &mut shown {
        if matches!(picture.look, Look::Herb(_)) {
            node.image = pictures.picture(picture.look.clone(), picture.pixels, &mut images);
        }
    }
}

#[cfg(test)]
mod tests;
