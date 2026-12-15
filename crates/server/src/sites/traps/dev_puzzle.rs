//! A puzzle trap put down by a dev tool (trap puzzles plan PR 3, the debug
//! API's `server.puzzle`): a site's trap on a cell as `dev.rs` puts one,
//! made safe by 2 or 3 parts on the player's level a few cells off (a lever
//! or wheel in a wall beside where there is one, else a floor stone), each
//! starting wrong, the player knowing all of it.

use shared::trap::{
    PartAt, PartKind, PartState, Puzzle, PuzzlePart, Safe, Safety, SafetyKind, SetTrap,
};

use super::dev::{DevTrap, put_dev_trap};
use super::{TrapPlace, trap_mut};
use crate::ServerWorld;
use crate::connections::Client;

/// Puts `order` down as a puzzle trap of `parts` parts, `trapped` or not:
/// the trap and where it is kept, or why not.
pub(crate) fn put_dev_puzzle(
    client: &mut Client,
    world: &mut ServerWorld,
    (order, parts, trapped): (DevTrap, usize, bool),
) -> Result<(SetTrap, TrapPlace), String> {
    let (tx, ty) = order.at;
    let order = DevTrap {
        safety: None,
        ..order
    };
    let visit = (client.visit.as_ref()).ok_or("not on a level")?;
    let level = visit.cells();
    let mut chosen: Vec<PuzzlePart> = Vec::new();
    let mut taken: Vec<(i64, i64)> = vec![(tx, ty), visit.position()];
    'rings: for ring in 2..=8_i64 {
        for dy in -ring..=ring {
            for dx in -ring..=ring {
                if chosen.len() == parts {
                    break 'rings;
                }
                let (x, y) = (tx + dx, ty + dy);
                let edge = dx.abs().max(dy.abs()) == ring;
                let apart = (taken.iter()).all(|&(ox, oy)| (x - ox).abs().max((y - oy).abs()) >= 2);
                if !edge || !apart || !level.is_walkable(x, y) {
                    continue;
                }
                let (place, cell) = visit.trap_cell((x, y)).ok_or("no traps kept there")?;
                let wall = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .map(|(wx, wy)| (x + wx, y + wy))
                    .find(|&(wx, wy)| level.cell(wx, wy).is_wall());
                let n = chosen.len();
                let kind = match (wall, n % 3) {
                    (Some(_), 0) => PartKind::Lever,
                    (Some(_), 1) => PartKind::Wheel,
                    _ => PartKind::FloorStone,
                };
                let wall = wall
                    .filter(|_| kind != PartKind::FloorStone)
                    .map(|(wx, wy)| (cell.0 + (wx - x) as i32, cell.1 + (wy - y) as i32));
                let wanted = [PartState::On, PartState::Off][n % 2];
                chosen.push(PuzzlePart {
                    kind,
                    at: PartAt {
                        level: place.index,
                        cell,
                        wall,
                    },
                    wanted,
                    now: wanted.flipped(),
                    clue_seed: n as u64,
                });
                taken.push((x, y));
            }
        }
    }
    let puzzle = Puzzle::new(chosen, trapped).ok_or("no room for its parts near it")?;
    let (trap, place) = put_dev_trap(client, world, order)?;
    let kept = trap_mut(world, place, trap.id).ok_or("the trap went")?;
    kept.safety = Some(Safety::new(SafetyKind::Puzzle, trap.at.cell()));
    kept.safe = Safe::Armed;
    kept.puzzle = Some(puzzle);
    let trap = kept.clone();
    client.detect_trap(place, &trap);
    Ok((trap, place))
}
