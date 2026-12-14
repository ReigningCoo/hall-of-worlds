//! A known safety clicked or tapped on the map (`dungeon_map`'s
//! `SafetyClicked`): a lever pulled, a key turned in a lock, something held
//! pushed into a hole, walking beside it first (`pending.rs`). A heat catch
//! is warmed by fire and a sky safety works by itself: a notice says so.

use bevy::prelude::*;
use shared::trap::{ByHand, SafetyKind, TrapAsk};

use super::asks::SafetyClicked;
use super::known::KnownTraps;
use super::pending::{Asking, Pending};
use crate::common::{CurrentDungeon, MapPosition};
use crate::notices::Notify;
use crate::player::Player;

/// How a safety is worked by hand, or what a notice says instead.
pub(super) fn by_hand(kind: SafetyKind) -> Result<ByHand, &'static str> {
    match kind {
        SafetyKind::Lever => Ok(ByHand::Pull),
        SafetyKind::Lock(_) => Ok(ByHand::Turn),
        SafetyKind::Hole => Ok(ByHand::Push),
        SafetyKind::HeatCatch => Err("A heat catch: warm it with fire, such as a Fire spell"),
        SafetyKind::Sky(_) => Err("It keeps its trap safe by itself, at its time"),
        SafetyKind::Puzzle => Err("Its parts are worked one at a time"),
    }
}

pub(super) fn take_safety_clicks(
    mut clicked: MessageReader<SafetyClicked>,
    (known, dungeon): (Res<KnownTraps>, Res<CurrentDungeon>),
    player: Single<&MapPosition, With<Player>>,
    mut asking: Asking,
    mut notify: MessageWriter<Notify>,
) {
    for &SafetyClicked { x, y } in clicked.read() {
        let Some((_, safety)) = known.safety_at(x, y) else {
            continue;
        };
        match by_hand(safety.kind) {
            Ok(by) => {
                let ask = TrapAsk::Work { at: safety.at, by };
                let standing = ((player.x, player.y), &dungeon.level, &*known);
                Pending::ask(&mut asking, ask, (x, y), standing);
            }
            Err(words) => {
                notify.write(Notify(words.to_owned()));
            }
        }
    }
}
