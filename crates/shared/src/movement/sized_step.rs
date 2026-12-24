//! A mob's step from one cell to the next for its size: mobs think in cells,
//! but their bodies are circles (free positions, PR 5). A slime also seeps
//! under closed doors (`clearance::Footing::Seeps`, Bestiary plan PR 15); a
//! flyer goes over water, holes and fences (`Footing::Flies`, PR 17); a fish
//! keeps to water (`Footing::Aquatic`, PR 19); a swan swims deep water as it
//! walks (`Footing::Swims`).

use super::{Step, mob_can_stand};
use crate::clearance::{Footing, check_segment_by, swims_in, under_door};
use crate::creature::Size;
use crate::dungeon::Level;
use crate::spot::Spot;

/// Where a mob of `size` stepping `step` from cell `from` lands, and how much
/// slower than walking freely, in thousandths (`clearance::squeeze_per_mille`).
/// The cell rule first (`mob_step_on_level`: never onto a World Gate); then
/// anyone bigger than Medium must also fit, its circle going from one cell's
/// middle to the other's (`check_segment`): a Large mob squeezes through a
/// doorway, a Giant never gets through one.
pub fn mob_step_sized(
    level: &Level,
    size: Size,
    from: (i64, i64),
    step: Step,
) -> Option<((i64, i64), u32)> {
    mob_step_sized_by(level, size, Footing::Walks, from, step)
}

/// `mob_step_sized` for a mob standing on `footing` (`mob::kind_footing`): a
/// slime's steps go under closed doors too.
pub fn mob_step_sized_by(
    level: &Level,
    size: Size,
    footing: Footing,
    from: (i64, i64),
    step: Step,
) -> Option<((i64, i64), u32)> {
    let to = mob_step_by(level, footing, from, step)?;
    if size <= Size::Medium {
        return Some((to, 1000));
    }
    let passage = check_segment_by(
        level,
        size,
        footing,
        Spot::middle_of(from),
        Spot::middle_of(to),
    )?;
    Some((to, passage.squeeze_per_mille))
}

/// `mob_can_stand` for a mob standing on `footing`: one seeping may stand
/// under a closed door too (`clearance::under_door`); one flying over water,
/// lava, holes and fences (`Cell::is_jumpable`; never a World Gate, a wall or
/// a closed door); a fish only in water (`clearance::swims_in`), never on
/// land; a swan deep water too. Floating mobs keep to the plain rule for now.
pub fn mob_can_stand_by(level: &Level, footing: Footing, x: i64, y: i64) -> bool {
    if footing == Footing::Aquatic {
        return swims_in(level, x, y);
    }
    mob_can_stand(level, x, y)
        || match footing {
            Footing::Seeps => under_door(level, x, y),
            Footing::Flies => level.cell(x, y).is_jumpable(),
            Footing::Swims => level.cell(x, y).is_deep_water(),
            Footing::Walks | Footing::Floats | Footing::Aquatic => false,
        }
}

/// `mob_step_on_level` for a mob standing on `footing`: onto a cell it can
/// stand on, or over one jumpable cell onto one beyond it (never for a fish,
/// which only swims).
pub fn mob_step_by(
    level: &Level,
    footing: Footing,
    from: (i64, i64),
    step: Step,
) -> Option<(i64, i64)> {
    let (x, y) = step.from(from);
    if mob_can_stand_by(level, footing, x, y) {
        return Some((x, y));
    }
    let (far_x, far_y) = step.from((x, y));
    let jumps =
        footing != Footing::Aquatic && level.cell(x, y).is_jumpable() && !level.is_walkable(x, y);
    (jumps && mob_can_stand_by(level, footing, far_x, far_y)).then_some((far_x, far_y))
}
