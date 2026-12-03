//! A click or tap while placing: where the ghost fits, the piece goes down
//! there; on a piece, asks to take it back (the server takes back only what
//! this character put there, `FurnitureAsk::Lift`).

use bevy::prelude::*;
use shared::protocol::{BenchAsk, ClientMessage, FurnitureAsk};

use super::Placing;
use crate::common::{ClickMode, CurrentDungeon, FurnitureClicked, PlacingGhost};
use crate::connection::ToServer;

pub(super) fn place_or_lift(
    mut clicked: MessageReader<FurnitureClicked>,
    (placing, mode, ghost): (Res<Placing>, Res<ClickMode>, Res<PlacingGhost>),
    dungeon: Res<CurrentDungeon>,
    mut to_server: MessageWriter<ToServer>,
) {
    for &FurnitureClicked { x, y } in clicked.read() {
        if *mode != ClickMode::PlaceOwn {
            continue;
        }
        let fits = ghost.fits == Some(Ok(()));
        let ask = match (ghost.piece, placing.item) {
            (Some(piece), Some(item)) if fits && piece.at == (x, y) => FurnitureAsk::Place {
                item,
                at: piece.at,
                facing: piece.facing,
            },
            _ => {
                let level = &dungeon.level;
                let there = level.furniture_on_top_at(x, y).or(level.furniture_at(x, y));
                if there.is_none() {
                    continue;
                }
                FurnitureAsk::Lift { at: (x, y) }
            }
        };
        to_server.write(ToServer(ClientMessage::Bench(BenchAsk::Own(ask))));
    }
}
