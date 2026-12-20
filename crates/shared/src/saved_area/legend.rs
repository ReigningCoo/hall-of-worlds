//! The letters cells are written as: one standard letter per kind of cell,
//! the common ones as in the tests' pictures and the debug API's
//! `server.cells`. A file's own `legend` may add letters or change these.

use std::collections::BTreeMap;

use crate::dungeon::Cell;

/// Every kind of cell with its standard letter. A garden is `*` here (the
/// debug API's `"` would need escaping in a RON string).
pub(super) const STANDARD: [(char, Cell); 32] = [
    ('.', Cell::Floor),
    ('#', Cell::Wall),
    ('+', Cell::Door),
    ('S', Cell::SecretDoor),
    (',', Cell::Ground),
    ('~', Cell::Water),
    ('^', Cell::Lava),
    ('=', Cell::Window),
    ('O', Cell::Hole),
    (';', Cell::CoveredGround),
    ('d', Cell::DirtTrack),
    ('g', Cell::GravelTrack),
    ('w', Cell::WoodenBoards),
    ('c', Cell::Cobblestone),
    ('f', Cell::Flagstones),
    ('s', Cell::DressedStone),
    ('*', Cell::Garden),
    ('D', Cell::BuildingDoor),
    ('b', Cell::BlindWindow),
    ('F', Cell::Field),
    ('|', Cell::Fence),
    ('G', Cell::FieldGate),
    ('h', Cell::HerbBed),
    ('W', Cell::WorldGate),
    ('`', Cell::Grass),
    ('T', Cell::Tree),
    ('-', Cell::Shallows),
    ('B', Cell::Bridge),
    ('A', Cell::Air),
    ('I', Cell::Ice),
    ('m', Cell::MurkyWater),
    ('M', Cell::Mud),
];

/// The standard letter a cell is written as (a match, so a new kind of cell
/// must be given one; `STANDARD` reads them back).
pub fn cell_mark(cell: Cell) -> char {
    match cell {
        Cell::Floor => '.',
        Cell::Wall => '#',
        Cell::Door => '+',
        Cell::SecretDoor => 'S',
        Cell::Ground => ',',
        Cell::Water => '~',
        Cell::Lava => '^',
        Cell::Window => '=',
        Cell::Hole => 'O',
        Cell::CoveredGround => ';',
        Cell::DirtTrack => 'd',
        Cell::GravelTrack => 'g',
        Cell::WoodenBoards => 'w',
        Cell::Cobblestone => 'c',
        Cell::Flagstones => 'f',
        Cell::DressedStone => 's',
        Cell::Garden => '*',
        Cell::BuildingDoor => 'D',
        Cell::BlindWindow => 'b',
        Cell::Field => 'F',
        Cell::Fence => '|',
        Cell::FieldGate => 'G',
        Cell::HerbBed => 'h',
        Cell::WorldGate => 'W',
        Cell::Grass => '`',
        Cell::Tree => 'T',
        Cell::Shallows => '-',
        Cell::Bridge => 'B',
        Cell::Air => 'A',
        Cell::Ice => 'I',
        Cell::MurkyWater => 'm',
        Cell::Mud => 'M',
    }
}

/// The cell a standard letter stands for.
pub fn standard_cell(mark: char) -> Option<Cell> {
    STANDARD
        .iter()
        .find(|(m, _)| *m == mark)
        .map(|(_, cell)| *cell)
}

/// The cell `mark` stands for in a level with its own `legend` (which wins
/// over the standard letters).
pub(super) fn cell_of(mark: char, legend: &BTreeMap<char, Cell>) -> Option<Cell> {
    legend.get(&mark).copied().or_else(|| standard_cell(mark))
}
