//! Whether a straight line between two points is clear of walls, and of fog
//! for sight.

use super::{CELL_UNITS, HALF_CELL, Level, WallShape, bars_of, line_hits_box};
use crate::fog::{OPAQUE, Through};
use crate::spot::{CELL_SPAN, Spot};

/// Fog counts on a cell a line passes through this far inside its edge, in
/// units, so a line grazing a corner doesn't count the cells round it.
const FOG_INSET: i64 = 4;

/// Whether the straight line between the middles of two cells misses every
/// wall and isn't stopped by fog: the rule sight goes by, for something else
/// that travels the same way.
pub fn line_is_clear(level: &Level, from: (i64, i64), to: (i64, i64)) -> bool {
    clear_line(
        level,
        (from.0 * CELL_UNITS, from.1 * CELL_UNITS),
        (to.0 * CELL_UNITS, to.1 * CELL_UNITS),
        Through::Sight,
    )
}

/// Whether the straight line between two places on a level (`spot::Spot`,
/// 240 units a cell) misses every wall and isn't stopped by fog: the same
/// rule, between creatures standing anywhere (a blow, choosing a spell's or a
/// shot's target).
pub fn spots_are_clear(level: &Level, from: Spot, to: Spot) -> bool {
    clear_between(level, from, to, Through::Sight)
}

/// Whether it misses every wall, whatever fog lies between: for what flies
/// (a shot, a missile, a beam).
pub(crate) fn walls_are_clear(level: &Level, from: Spot, to: Spot) -> bool {
    clear_between(level, from, to, Through::Light)
}

fn clear_between(level: &Level, from: Spot, to: Spot, through: Through) -> bool {
    let units = |u: i64| (u * CELL_UNITS).div_euclid(CELL_SPAN);
    clear_line(
        level,
        (units(from.x), units(from.y)),
        (units(to.x), units(to.y)),
        through,
    )
}

/// Whether the straight line between two points (in units) misses every wall
/// and, for sight, isn't stopped by fog: the fog of the cells it passes
/// through (the end cells never) adds up until it reaches `fog::OPAQUE`.
/// Goes through the cells it crosses, column by column from `from`.
pub(super) fn clear_line(
    level: &Level,
    from: (i64, i64),
    to: (i64, i64),
    through: Through,
) -> bool {
    let foggy = through == Through::Sight && level.has_fog();
    let mut fog = 0;
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let (first, last) = (cell_of(from.0), cell_of(to.0));
    let step = if last >= first { 1 } else { -1 };
    let ends = [(first, cell_of(from.1)), (last, cell_of(to.1))];
    let mut column = first;
    loop {
        // The part of the line in this column.
        let left = (column * CELL_UNITS - HALF_CELL).max(from.0.min(to.0));
        let right = (column * CELL_UNITS + HALF_CELL).min(from.0.max(to.0));
        let (y1, y2) = if dx == 0 {
            (from.1, to.1)
        } else {
            (
                from.1 + (left - from.0) * dy / dx,
                from.1 + (right - from.0) * dy / dx,
            )
        };
        // One unit more each way, as the divisions above round.
        let (top, bottom) = (cell_of(y1.min(y2) - 1), cell_of(y1.max(y2) + 1));
        for row in top..=bottom {
            if let Some(shape) = level.wall_shape(column, row)
                && line_hits_wall(from, to, (column, row), shape)
            {
                return false;
            }
            // A closed door stands across its whole cell.
            if let Some((low, high)) = level.door_bar(column, row)
                && line_hits_box(from, to, low, high)
            {
                return false;
            }
            // Fog hides what is behind it, not itself.
            if foggy && !ends.contains(&(column, row)) {
                fog += fog_crossed(level, from, to, (column, row));
                if fog >= OPAQUE {
                    return false;
                }
            }
        }
        if column == last {
            return true;
        }
        column += step;
    }
}

/// The fog a line counts on `cell`: steam (`OPAQUE` or more) wherever the line
/// comes near it, as steam always blocked; thinner fog only where the line
/// passes through the cell.
fn fog_crossed(level: &Level, from: (i64, i64), to: (i64, i64), cell: (i64, i64)) -> u32 {
    let fog = u32::from(level.fog_at(cell.0, cell.1));
    if fog == 0 || fog >= OPAQUE {
        return fog;
    }
    let inner = HALF_CELL - FOG_INSET;
    let (cx, cy) = (cell.0 * CELL_UNITS, cell.1 * CELL_UNITS);
    if line_hits_box(from, to, (cx - inner, cy - inner), (cx + inner, cy + inner)) {
        fog
    } else {
        0
    }
}

/// The cell a coordinate (in units) is in.
pub(super) fn cell_of(units: i64) -> i64 {
    (units + HALF_CELL).div_euclid(CELL_UNITS)
}

/// Whether a line touches the wall in `cell`. The wall is two bars crossing
/// at the cell's centre.
pub(super) fn line_hits_wall(
    from: (i64, i64),
    to: (i64, i64),
    cell: (i64, i64),
    shape: WallShape,
) -> bool {
    bars_of(cell, shape)
        .iter()
        .any(|&(low, high)| line_hits_box(from, to, low, high))
}
