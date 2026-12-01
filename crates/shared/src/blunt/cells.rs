//! The size grid: which lengths of head and handle make which cell, by build,
//! and what each cell is called.

use super::Build;

/// How much of a weapon's length takes one more cell, as for blades.
pub(super) const CELL_LENGTH: u32 = 200;
/// The share out of 100 of weapons asked for by a creature smaller than
/// ordinary that are scaled even though an ordinary one fits, and for one
/// larger, as for blades.
pub(super) const SCALED_PERCENT_SMALL: u64 = 10;
pub(super) const SCALED_PERCENT_LARGE: u64 = 40;

/// A range of lengths: from the first, up to but not including the last.
pub(super) type Span = (u16, u16);

/// No head at all: a stick's, or a knuckleduster's handle.
pub(super) const NONE: Span = (0, 1);

/// One place in the size grid that may be made, and what it is usually called.
/// Anything not listed is never made.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cell {
    pub(super) build: Build,
    pub(super) head: Span,
    pub(super) handle: Span,
    pub(super) generic: &'static str,
}

const fn cell(build: Build, head: Span, handle: Span, generic: &'static str) -> Cell {
    Cell {
        build,
        head,
        handle,
        generic,
    }
}

/// The size grid, by build (research's proposed grids, lengths the whole
/// weapon's in millimetres). Between them, these say what is never made.
pub(super) const CELLS: [Cell; 20] = [
    cell(Build::Shaft, NONE, (100, 300), "Fist Stick"),
    cell(Build::Shaft, NONE, (300, 1000), "Stick"),
    cell(Build::Shaft, NONE, (1000, 1700), "Short Staff"),
    cell(Build::Shaft, NONE, (1700, 2800), "Staff"),
    cell(Build::Thickened, (40, 200), (120, 300), "Cosh"),
    cell(Build::Thickened, (200, 400), (100, 300), "Club"),
    cell(Build::Thickened, (100, 400), (300, 600), "Club"),
    cell(Build::Thickened, (80, 600), (600, 1000), "War Club"),
    cell(Build::Thickened, (80, 400), (1000, 1600), "War Club"),
    cell(Build::Thickened, (400, 800), (1000, 1600), "Great Club"),
    cell(Build::Top, (50, 150), (300, 700), "Mace"),
    cell(Build::Top, (100, 250), (700, 2300), "Long Mace"),
    cell(Build::Side, (60, 250), (250, 800), "War Hammer"),
    cell(Build::Side, (100, 500), (800, 1500), "Maul"),
    cell(Build::Side, (150, 400), (1500, 2100), "Pole Hammer"),
    cell(Build::Joined, (50, 400), (200, 700), "Flail"),
    cell(Build::Joined, (50, 1500), (700, 1900), "Great Flail"),
    cell(Build::Cord, (20, 150), (300, 6001), "Chain Weapon"),
    cell(Build::Lash, (30, 6001), (100, 1000), "Whip"),
    cell(Build::Hand, (80, 140), NONE, "Knuckles"),
];

pub(super) fn within(span: Span, length: u16) -> bool {
    span.0 <= length && length < span.1
}

pub(super) fn cell_of(build: Build, head: u16, handle: u16) -> Option<&'static Cell> {
    CELLS
        .iter()
        .find(|cell| cell.build == build && within(cell.head, head) && within(cell.handle, handle))
}

/// The lengths two spans share, if any.
pub(super) fn overlap(one: Span, other: Span) -> Option<Span> {
    let span = (one.0.max(other.0), one.1.min(other.1));
    (span.0 < span.1).then_some(span)
}

/// How long it is from end to end as far as carrying it goes: a head across the
/// haft adds nothing, a joined head folds back along the handle (sections
/// beside each other), a cord is coiled and a lash coiled beside its handle.
pub(super) fn carried(build: Build, head: u16, handle: u16, sections: u8) -> u16 {
    match build {
        Build::Shaft | Build::Thickened | Build::Top => head + handle,
        Build::Side | Build::Lash => handle,
        Build::Joined => {
            let piece = head / (sections.max(2) as u16 - 1);
            handle.max(piece)
        }
        Build::Cord if handle < 1000 => 200,
        Build::Cord => 400,
        Build::Hand => 100,
    }
}
