//! A cell chosen on the map while choosing (`choosing.rs`): for Disarm Trap
//! the known trap nearest it (within a cell, so a door's or chest's trap is
//! found by clicking near it), for Set Trap where the piece would go
//! (`place.rs`); then asked, walking into reach first (`pending.rs`).

use bevy::prelude::*;
use shared::trap::{CarriedTrap, TrapAsk};

use super::asks::TrapPicked;
use super::choosing::Choosing;
use super::disarm::nearest;
use super::known::KnownTraps;
use super::pending::{Asking, Pending};
use super::place::trap_at;
use crate::common::{CurrentDungeon, MapPosition};
use crate::inventory::Carried;
use crate::notices::Notify;
use crate::player::Player;

pub(super) fn take_picked(
    mut picked: MessageReader<TrapPicked>,
    mut choosing: ResMut<Choosing>,
    (known, dungeon, carried): (Res<KnownTraps>, Res<CurrentDungeon>, Res<Carried>),
    player: Single<&MapPosition, With<Player>>,
    mut asking: Asking,
    mut notify: MessageWriter<Notify>,
) {
    for &TrapPicked { x, y } in picked.read() {
        let player = (player.x, player.y);
        let level = &dungeon.level;
        match *choosing {
            Choosing::Off => {}
            Choosing::Disarm => match nearest(&known.0, (x, y), 1) {
                Some(trap) => {
                    let at = (known.0.iter()).find(|t| t.id == trap).map(|t| t.at.cell());
                    let near = at.map_or((x, y), |(tx, ty)| (i64::from(tx), i64::from(ty)));
                    let ask = TrapAsk::Disarm { trap };
                    Pending::ask(&mut asking, ask, near, (player, level, &known));
                }
                None => {
                    notify.write(Notify("No trap you know of there".to_owned()));
                }
            },
            Choosing::Set { item, after } => {
                let piece = carried
                    .0
                    .find(item)
                    .and_then(CarriedTrap::of)
                    .map(|c| c.piece);
                match piece.and_then(|piece| trap_at(piece, (x, y), level, player)) {
                    Some(at) => {
                        let (cx, cy) = at.cell();
                        let near = (i64::from(cx), i64::from(cy));
                        let ask = TrapAsk::Set { item, at, after };
                        Pending::ask(&mut asking, ask, near, (player, level, &known));
                    }
                    None => {
                        notify.write(Notify("It can't be set there".to_owned()));
                    }
                }
            }
        }
        *choosing = Choosing::Off;
    }
}
