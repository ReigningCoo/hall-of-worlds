//! The piece being put down where the pointer is, and whether it may go
//! there by the server's own rule (`shared::inn::may_place`), for
//! `dungeon_map` to draw.

use bevy::prelude::*;
use shared::inn::{PlaceRefused, may_place, own_room_at};
use shared::protocol::LevelKind;

use super::Placing;
use super::choose::candidates;
use crate::common::{ClickMode, CurrentDungeon, PlacingGhost, SpotPosition};
use crate::inventory::{Carried, GroundInReach};
use crate::player::Player;

/// Keeps `PlacingGhost`'s piece and fit; none while not placing.
pub(super) fn make_ghost(
    placing: Res<Placing>,
    mode: Res<ClickMode>,
    (carried, ground): (Res<Carried>, Res<GroundInReach>),
    dungeon: Res<CurrentDungeon>,
    player: Single<&SpotPosition, With<Player>>,
    mut ghost: ResMut<PlacingGhost>,
) {
    let candidates = candidates(&carried, &ground);
    let form = (placing.item)
        .and_then(|id| candidates.iter().find(|item| item.id == id))
        .and_then(|item| item.furniture());
    let piece = match (*mode == ClickMode::PlaceOwn, form, ghost.under) {
        (true, Some(form), Some(under)) => Some(form.piece(under, placing.facing)),
        _ => None,
    };
    let fits = piece.map(|piece| {
        let info = dungeon
            .info
            .as_ref()
            .filter(|info| info.kind == LevelKind::Inn);
        let index = info.map(|info| info.index);
        let tier = index.and_then(|index| own_room_at(index, player.0.cell()));
        match (index, tier) {
            (Some(index), Some(tier)) => may_place(&dungeon.level, index, tier, &piece),
            _ => Err(PlaceRefused::NotYourRoom),
        }
    });
    if ghost.piece != piece || ghost.fits != fits {
        ghost.piece = piece;
        ghost.fits = fits;
    }
}
