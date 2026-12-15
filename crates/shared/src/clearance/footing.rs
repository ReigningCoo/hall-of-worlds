//! Where a creature's middle may stand.

use crate::dungeon::{Cell, Level};

/// Whether a creature's middle may stand in cell `(x, y)`: walkable ground, or
/// a fence's or tree's cell (a fruit plant's with a trunk too) beside the
/// fence or trunk (they block only where
/// they stand: `cell_blockers`). Liquid and holes can only be jumped.
pub fn has_footing(level: &Level, x: i64, y: i64) -> bool {
    level.is_walkable(x, y)
        || matches!(level.cell(x, y), Cell::Fence | Cell::Tree)
        || level.has_trunk(x, y)
}

/// What a creature can stand on besides walkable ground (`Gait::footing`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Footing {
    /// Walkable ground only.
    #[default]
    Walks,
    /// Deep water too, swum (`Gait::swims_deep`).
    Swims,
    /// Holes and water too, floated over (a spell's Levitate).
    Floats,
    /// Closed doors too, locked ones included, passed under (a slime:
    /// `mob::kind_footing`). Never walls, secret doors or windows.
    Seeps,
    /// Over water, lava, holes and fences too, flown (`shared::flight`: a
    /// bird's or a floating eye's). Never through walls, windows or closed
    /// doors.
    Flies,
    /// Water only, swum, never leaving it (a fish's: `shared::swim`): deep
    /// water and shallows (`swims_in`), never dry ground, mud, lava or holes,
    /// and never jumped out of.
    Aquatic,
}

/// `has_footing` for someone who may swim deep water (`Gait::swims_deep`):
/// water too for them (never lava), as `movement::step_on_level_by` allows;
/// someone floating (Levitate), holes and water; someone seeping, closed
/// doors (`under_door`); someone flying, anything jumpable (liquid, holes,
/// fences); a fish (`Footing::Aquatic`) only water (`swims_in`).
pub fn has_footing_by(level: &Level, footing: Footing, x: i64, y: i64) -> bool {
    if footing == Footing::Aquatic {
        return swims_in(level, x, y);
    }
    has_footing(level, x, y)
        || match footing {
            Footing::Walks => false,
            Footing::Seeps => under_door(level, x, y),
            Footing::Swims => level.cell(x, y).is_deep_water(),
            Footing::Floats => level.cell(x, y).is_deep_water() || level.cell(x, y) == Cell::Hole,
            Footing::Flies => level.cell(x, y).is_jumpable(),
            Footing::Aquatic => false, // Answered above.
        }
}

/// Whether a fish may be in `(x, y)` (`Footing::Aquatic`): deep water
/// (`Cell::is_deep_water`: the sea, lakes, a river's deep channel) or the
/// shallows (the sea's edge, a river waded), never mud.
pub fn swims_in(level: &Level, x: i64, y: i64) -> bool {
    let cell = level.cell(x, y);
    cell.is_deep_water() || cell == Cell::Shallows
}

/// Whether `(x, y)` is a closed door (locked or not) that someone seeping
/// passes under: a door's cell, never a secret door's (a wall while shut).
pub fn under_door(level: &Level, x: i64, y: i64) -> bool {
    level.cell(x, y) == Cell::Door && level.is_shut(x, y)
}
