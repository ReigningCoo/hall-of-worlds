//! Where things go in a stock grid: the first place they fit, or where they were
//! let go.

use shared::creature::Size;
use shared::item::{ItemKind, Placed, Shape};

/// The longest side of any kind of item at its largest: what the empty rows must
/// have room for, however it is turned.
pub(super) fn longest_side() -> u8 {
    let shapes = ItemKind::ALL
        .iter()
        .map(|kind| kind.def().shape.scaled(Size::Giant));
    shapes
        .flat_map(|shape| [shape.width, shape.height])
        .max()
        .unwrap_or(1)
}

/// How many rows a grid has: all it holds, and room for the largest thing below,
/// but no more than can be counted (`Placed`).
pub(super) fn rows_for(stock: &[Placed]) -> u8 {
    u8::try_from(rows_with(lowest(stock))).unwrap_or(u8::MAX)
}

/// How many rows down things reach.
fn lowest<'a>(stock: impl IntoIterator<Item = &'a Placed>) -> u16 {
    let cells = stock.into_iter().flat_map(|placed| placed.cells());
    cells.map(|(_, y)| u16::from(y) + 1).max().unwrap_or(0)
}

/// The rows down to the lowest thing, and room for the largest below it.
fn rows_with(lowest: u16) -> u16 {
    lowest + u16::from(longest_side())
}

/// The cells of a grid that things are on.
pub(super) struct Taken {
    columns: u8,
    /// Whether each is taken, row by row, for every row that can be counted.
    cells: Vec<bool>,
    /// How many rows down things reach.
    lowest: u16,
}

impl Taken {
    pub fn of<'a>(columns: u8, stock: impl IntoIterator<Item = &'a Placed>) -> Self {
        let mut taken = Self {
            columns,
            cells: vec![false; usize::from(columns) * (usize::from(u8::MAX) + 1)],
            lowest: 0,
        };
        for placed in stock {
            taken.add(placed);
        }
        taken
    }

    pub fn add(&mut self, placed: &Placed) {
        for (x, y) in placed.cells().filter(|&(x, _)| x < self.columns) {
            self.cells[usize::from(y) * usize::from(self.columns) + usize::from(x)] = true;
        }
        self.lowest = self.lowest.max(lowest([placed]));
    }

    fn is_taken(&self, x: i32, y: i32) -> bool {
        self.cells[y as usize * usize::from(self.columns) + x as usize]
    }

    /// Whether a shape's cells are all free with its corner here, and all in
    /// rows that can be counted.
    fn fits(&self, shape: Shape, x: i32, y: i32) -> bool {
        let last_row = i32::from(u8::MAX);
        x >= 0
            && y >= 0
            && y + i32::from(shape.height) <= last_row
            && shape.cells().all(|(cell_x, cell_y)| {
                let (x, y) = (x + i32::from(cell_x), y + i32::from(cell_y));
                x < i32::from(self.columns) && !self.is_taken(x, y)
            })
    }

    /// The first place a shape fits, along each row from the left; at the
    /// latest below everything, unless the grid is as long as it can be.
    pub fn first_place(&self, shape: Shape) -> Option<(u8, u8)> {
        let rows = i32::from(rows_with(self.lowest));
        let found = (0..rows)
            .flat_map(|y| (0..i32::from(self.columns)).map(move |x| (x, y)))
            .find(|&(x, y)| self.fits(shape, x, y));
        match found {
            Some((x, y)) => Some((x as u8, y as u8)),
            // Wider than the grid: on its own, sticking out.
            None if shape.width > self.columns => {
                let in_reach = rows + i32::from(shape.height) <= i32::from(u8::MAX);
                in_reach.then_some((0, rows as u8))
            }
            None => None,
        }
    }

    /// Where something let go here ends up: there if it fits, or else the first
    /// place, if there is one.
    pub fn landing(&self, shape: Shape, wanted: (i32, i32)) -> Option<(u8, u8)> {
        if self.fits(shape, wanted.0, wanted.1) {
            Some((wanted.0 as u8, wanted.1 as u8))
        } else {
            self.first_place(shape)
        }
    }
}
