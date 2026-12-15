//! `server.puzzle` (trap puzzles plan PR 3): a puzzle trap put beside a
//! player, made safe by 2 or 3 parts a few cells off on their level, all of
//! it known to them; answers the trap and its parts, and every part on
//! their level whichever trap it works.

use bevy::prelude::*;
use serde::Deserialize;
use shared::trap::Puzzle;

use super::super::{BrpResult, Value, json, params, refused};
use super::trap::piece_named;
use crate::sites::traps::{DevTrap, parts_on, put_dev_puzzle};
use crate::{Connections, ServerWorlds};

#[derive(Deserialize)]
pub(super) struct PuzzleParams {
    /// Which connected player, in `server.state`'s order.
    #[serde(default)]
    player: usize,
    /// The device, by name ("Pit", "Spikes"...); a pit by default.
    #[serde(default = "pit")]
    piece: String,
    /// Cells from the player, east and south.
    #[serde(default)]
    dx: i64,
    #[serde(default)]
    dy: i64,
    /// 2 or 3.
    #[serde(default = "two")]
    parts: usize,
    /// A wrong flip sets it off.
    #[serde(default)]
    trapped: bool,
}

fn pit() -> String {
    "Pit".to_owned()
}

fn two() -> usize {
    2
}

/// A puzzle's parts for an answer: kind, level, cell, wall, wanted, now.
pub(super) fn parts_json(puzzle: &Puzzle) -> Value {
    let parts: Vec<Value> = (puzzle.parts.iter())
        .map(|part| {
            json!({
                "kind": format!("{:?}", part.kind),
                "level": part.at.level,
                "cell": part.at.cell,
                "wall": part.at.wall,
                "wanted": format!("{:?}", part.wanted),
                "now": format!("{:?}", part.now),
            })
        })
        .collect();
    json!({ "trapped": puzzle.trapped, "solved": puzzle.is_solved(), "parts": parts })
}

/// `server.puzzle { "piece": "Pit", "dx": 1, "parts": 3, "trapped": true }`:
/// puts it down; answers its id, its parts, and every part on the level.
pub(super) fn puzzle(
    In(request): In<Option<Value>>,
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
) -> BrpResult {
    let p: PuzzleParams = params(request)?;
    let piece = piece_named(&p.piece).ok_or_else(|| refused(format!("no piece {}", p.piece)))?;
    let client = (connections.clients_mut().get_mut(p.player))
        .ok_or_else(|| refused(format!("no player {}", p.player)))?;
    let visit = (client.visit.as_ref()).ok_or_else(|| refused("not on a level".to_owned()))?;
    let (px, py) = visit.position();
    let (x, y) = (px + p.dx, py + p.dy);
    let order = DevTrap {
        piece,
        at: (x, y),
        identified: true,
        seen: false,
        safety: None,
    };
    let world = worlds.of(client.world);
    let (trap, place) =
        put_dev_puzzle(client, world, (order, p.parts, p.trapped)).map_err(refused)?;
    let level: Vec<Value> = (parts_on(world, place).into_iter())
        .map(|here| {
            json!({
                "trap": here.trap.id.to_string(),
                "number": here.index,
                "kind": format!("{:?}", here.part.kind),
                "cell": here.part.at.cell,
                "now": format!("{:?}", here.part.now),
            })
        })
        .collect();
    Ok(json!({
        "id": trap.id.to_string(),
        "x": x,
        "y": y,
        "puzzle": trap.puzzle.as_ref().map(parts_json),
        "on_level": level,
    }))
}
