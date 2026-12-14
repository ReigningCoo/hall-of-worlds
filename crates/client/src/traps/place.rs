//! Where on a level a trap or trigger would be set for a cell chosen: a
//! chest or door there if the piece goes on one, else the ground, else a
//! wall beside (an arrow trap: the wall cell and the open cell in front of
//! it, nearest the player), as the server checks (`sites/traps/set.rs`).

use shared::dungeon::{Cell, Level};
use shared::furniture::Furniture;
use shared::trap::{Mount, TrapAt, TrapPiece};

/// The four cells beside one, north, east, south, west.
const BESIDE: [(i64, i64); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// Where `piece` would be set for cell `(x, y)` chosen with the player at
/// `player`, if anywhere.
pub(super) fn trap_at(
    piece: TrapPiece,
    (x, y): (i64, i64),
    level: &Level,
    player: (i64, i64),
) -> Option<TrapAt> {
    let mounts = piece.mounts();
    let small = |v: i64| i32::try_from(v).ok();
    if mounts.contains(&Mount::Chest)
        && let Some(chest) = (level.furniture()).find(|p| {
            matches!(p.furniture, Furniture::Chest { .. }) && p.cells().any(|c| c == (x, y))
        })
    {
        let (cx, cy) = chest.at;
        return Some(TrapAt::Chest {
            x: small(cx)?,
            y: small(cy)?,
        });
    }
    if mounts.contains(&Mount::Door) && level.cell(x, y) == Cell::Door {
        return Some(TrapAt::Door {
            x: small(x)?,
            y: small(y)?,
        });
    }
    if mounts.contains(&Mount::Ground) && level.is_walkable(x, y) {
        return Some(TrapAt::Cell {
            x: small(x)?,
            y: small(y)?,
        });
    }
    if !mounts.contains(&Mount::Wall) {
        return None;
    }
    let (front, wall) = if level.cell(x, y).is_wall() {
        let front = (BESIDE.iter())
            .map(|(dx, dy)| (x + dx, y + dy))
            .filter(|&(fx, fy)| level.is_walkable(fx, fy))
            .min_by_key(|&(fx, fy)| (fx - player.0).abs().max((fy - player.1).abs()))?;
        (front, (x, y))
    } else if level.is_walkable(x, y) {
        let wall = (BESIDE.iter())
            .map(|(dx, dy)| (x + dx, y + dy))
            .find(|&(wx, wy)| level.cell(wx, wy).is_wall())?;
        ((x, y), wall)
    } else {
        return None;
    };
    Some(TrapAt::Wall {
        x: small(front.0)?,
        y: small(front.1)?,
        wall: (small(wall.0)?, small(wall.1)?),
    })
}

#[cfg(test)]
mod tests;
