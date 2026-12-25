//! Where each known trap's mark and its safety go: the overlay or seen
//! model on the trap's cell, a frame round its door or chest, a safety on
//! its wall's face towards the open cell nearest the trap (a lock on the
//! trap's own cell), a puzzle's part on its wall's face towards the cell
//! it is worked from, or on its cell (a floor stone). `picking.rs` finds
//! safeties and parts by the same places.

use bevy::prelude::*;
use shared::door::Side;
use shared::dungeon::Level;
use shared::id::Id;
use shared::trap::{KnownPart, KnownSafety, KnownTrap, PartKind, SafetyKind, TrapAt};

use super::super::cell_centre;
use super::super::decor::{WALL_FACE, turn_to};
use super::super::ground_hit::Ground;
use super::look::{SafetyLook, TrapLook};

/// What a drawn model is known by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Key {
    Mark(Id),
    Safety(Id),
    /// A puzzle's part, by the cell it is worked from and its wall: two may
    /// be in one wall, a side each.
    Part((i32, i32), Option<(i32, i32)>),
}

/// One model to draw: its key, look, the cells it shows on and its place.
pub(super) struct Wanted {
    pub(super) key: Key,
    pub(super) look: TrapLook,
    pub(super) cells: Vec<(i64, i64)>,
    pub(super) place: Transform,
}

/// Everything to draw for the traps and puzzle parts known on `level`.
pub(super) fn wanted(
    (known, parts): (&[KnownTrap], &[KnownPart]),
    level: &Level,
    ground: Ground,
) -> Vec<Wanted> {
    let mut all: Vec<Wanted> = (parts.iter())
        .filter_map(|part| {
            let (look, cells, place) = part_place(part, level, ground)?;
            let key = Key::Part(part.cell, part.wall);
            Some(Wanted {
                key,
                look,
                cells,
                place,
            })
        })
        .collect();
    for trap in known {
        let (x, y) = trap.at.cell();
        let (x, y) = (i64::from(x), i64::from(y));
        let on_ground = |x, y| {
            let at = cell_centre(ground.origin(), x, y).with_y(ground.at(x, y));
            Transform::from_translation(at)
        };
        let (look, cells, place) = match trap.at {
            TrapAt::Door { .. } => {
                let east_west = level.cell(x - 1, y).is_wall() || level.cell(x + 1, y).is_wall();
                (TrapLook::Door { east_west }, vec![(x, y)], on_ground(x, y))
            }
            TrapAt::Chest { .. } => {
                let piece = level.furniture_at(x, y);
                let size = piece.map_or((1, 1), |piece| piece.size);
                let cells: Vec<_> = piece.map_or(vec![(x, y)], |piece| piece.cells().collect());
                let middle = Vec2::new(f32::from(size.0) - 1.0, f32::from(size.1) - 1.0) / 2.0;
                let mut place = on_ground(x, y);
                place.translation += Vec3::new(middle.x, 0.0, middle.y) * super::super::CELL_SIZE;
                (TrapLook::Chest(size), cells, place)
            }
            TrapAt::Cell { .. } | TrapAt::Wall { .. } => {
                let parts = trap.safety.map_or(0, |safety| safety.parts);
                let look = match (trap.seen, trap.piece) {
                    (true, Some(piece)) => TrapLook::Seen(piece),
                    (_, piece) => TrapLook::Overlay(piece, parts),
                };
                (look, vec![(x, y)], on_ground(x, y))
            }
        };
        all.push(Wanted {
            key: Key::Mark(trap.id),
            look,
            cells,
            place,
        });
        let safety = trap
            .safety
            .and_then(|safety| safety_place(safety, (x, y), level, ground));
        if let Some((look, cells, place)) = safety {
            all.push(Wanted {
                key: Key::Safety(trap.id),
                look: TrapLook::Safety(look),
                cells,
                place,
            });
        }
    }
    all
}

/// A safety's look, the cells it shows on and its place.
pub(super) type Placed = (SafetyLook, Vec<(i64, i64)>, Transform);

/// A safety's look, the cells it shows on and its place, for a trap at
/// `trap`; none for a sky safety, or a wall with no open cell beside it.
pub(super) fn safety_place(
    safety: KnownSafety,
    trap: (i64, i64),
    level: &Level,
    ground: Ground,
) -> Option<Placed> {
    let (sx, sy) = (i64::from(safety.at.0), i64::from(safety.at.1));
    let look = match safety.kind {
        SafetyKind::Lever => SafetyLook::Lever,
        SafetyKind::Hole => SafetyLook::Hole,
        SafetyKind::HeatCatch => SafetyLook::HeatCatch,
        SafetyKind::Lock(_) => {
            let at = cell_centre(ground.origin(), sx, sy).with_y(ground.at(sx, sy));
            return Some((
                SafetyLook::Lock,
                vec![(sx, sy)],
                Transform::from_translation(at),
            ));
        }
        SafetyKind::Sky(_) | SafetyKind::Puzzle => return None,
    };
    let side = [Side::North, Side::East, Side::South, Side::West]
        .into_iter()
        .filter(|side| {
            let (fx, fy) = side.beside((sx, sy));
            level.is_walkable(fx, fy)
        })
        .min_by_key(|side| {
            let (fx, fy) = side.beside((sx, sy));
            (fx - trap.0).pow(2) + (fy - trap.1).pow(2)
        })?;
    let front = side.beside((sx, sy));
    let out = Vec3::new((front.0 - sx) as f32, 0.0, (front.1 - sy) as f32);
    let at = cell_centre(ground.origin(), sx, sy) + out * WALL_FACE;
    let at = at.with_y(ground.at(front.0, front.1));
    let place = Transform::from_translation(at).with_rotation(turn_to(side));
    Some((look, vec![(sx, sy), front], place))
}

/// A part's look, the cells it shows on and its place.
pub(super) type PartPlaced = (TrapLook, Vec<(i64, i64)>, Transform);

/// A puzzle part's look, the cells it shows on and its place: a floor
/// stone on its cell, a lever or wheel on its wall's face towards the cell
/// it is worked from.
pub(super) fn part_place(part: &KnownPart, level: &Level, ground: Ground) -> Option<PartPlaced> {
    let look = TrapLook::Part(part.kind, part.now);
    let (cx, cy) = (i64::from(part.cell.0), i64::from(part.cell.1));
    let wall = match (part.kind, part.wall) {
        (PartKind::FloorStone, _) | (_, None) => {
            let at = cell_centre(ground.origin(), cx, cy).with_y(ground.at(cx, cy));
            return Some((look, vec![(cx, cy)], Transform::from_translation(at)));
        }
        (_, Some((wx, wy))) => (i64::from(wx), i64::from(wy)),
    };
    let side = [Side::North, Side::East, Side::South, Side::West]
        .into_iter()
        .min_by_key(|side| {
            let (fx, fy) = side.beside(wall);
            let open = i64::from(!level.is_walkable(fx, fy));
            ((fx - cx).pow(2) + (fy - cy).pow(2), open)
        })?;
    let front = side.beside(wall);
    let out = Vec3::new((front.0 - wall.0) as f32, 0.0, (front.1 - wall.1) as f32);
    let at = cell_centre(ground.origin(), wall.0, wall.1) + out * WALL_FACE;
    let at = at.with_y(ground.at(front.0, front.1));
    let place = Transform::from_translation(at).with_rotation(turn_to(side));
    Some((look, vec![wall, front], place))
}
