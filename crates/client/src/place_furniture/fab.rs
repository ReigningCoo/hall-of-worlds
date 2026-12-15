//! Taking furniture back in the menu of choices (FAB menu plan PR 3): in the
//! player's own room at The Way Inn, a piece of furniture there (a bench or
//! rack, or any piece on the ground pointed at) has Take back, asked as a
//! click while placing asks (`clicks.rs`). The server takes back only what
//! this character put down, with nothing on it or in it; turning a piece
//! once down is left for later (it would need its own ask).

use bevy::prelude::*;
use shared::inn::own_room_at;
use shared::protocol::{BenchAsk, ClientMessage, FurnitureAsk, LevelKind};

use crate::common::{
    CurrentDungeon, FabChosen, FabIcon, FabItem, FabMenu, FabPart, FabThing, MapPosition, fab_slot,
};
use crate::connection::ToServer;
use crate::player::Player;

const TAKE_BACK: &str = "furniture.take_back";

/// The cell of a piece of furniture in the player's own room, with the
/// player in it too.
fn own_piece(menu: &FabMenu, dungeon: &CurrentDungeon, player: &MapPosition) -> Option<(i64, i64)> {
    let info = (dungeon.info.as_ref()).filter(|info| info.kind == LevelKind::Inn)?;
    let target = menu.target()?;
    let cell = match target.part {
        FabPart::Piece(piece) => piece.at,
        _ if matches!(target.thing, FabThing::Ground | FabThing::Place) => target.cell?,
        _ => return None,
    };
    own_room_at(info.index, (player.x, player.y))?;
    own_room_at(info.index, cell)?;
    let level = &dungeon.level;
    level
        .furniture_on_top_at(cell.0, cell.1)
        .or(level.furniture_at(cell.0, cell.1))?;
    Some(cell)
}

/// Offers Take back on furniture in the player's own room.
pub(super) fn offer_take_back(
    mut menu: ResMut<FabMenu>,
    dungeon: Res<CurrentDungeon>,
    player: Single<&MapPosition, With<Player>>,
) {
    if own_piece(&menu, &dungeon, &player).is_some() {
        let icon = FabIcon::Icon("lorc/return-arrow");
        menu.offer(FabItem::new(
            TAKE_BACK,
            icon,
            "Take back",
            fab_slot::TAKE_BACK,
        ));
    }
}

/// Take back picked: asked of the server.
pub(super) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    mut to_server: MessageWriter<ToServer>,
) {
    for chosen in chosen.read().filter(|c| c.key == TAKE_BACK) {
        let at = match chosen.target.part {
            FabPart::Piece(piece) => Some(piece.at),
            _ => chosen.target.cell,
        };
        if let Some(at) = at {
            let ask = BenchAsk::Own(FurnitureAsk::Lift { at });
            to_server.write(ToServer(ClientMessage::Bench(ask)));
        }
    }
}
