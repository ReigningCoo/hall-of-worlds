//! Making room for a way out: open ground on and round a cell, as a Dev
//! Area's stairs have (`site::dev_area`'s `clear_round`).

use super::SavedLevel;
use super::legend::{cell_mark, cell_of};
use crate::dungeon::Cell;

impl SavedLevel {
    /// Open ground on `at` (unless it is already somewhere to stand that
    /// is no door, gate, water or World Gate) and where trees or liquids are
    /// round it, walls and fences left standing; the plants there and the
    /// furniture on `at` taken away, so nothing grows or stands on stairs
    /// put there. Cells off the level are left alone.
    pub fn clear_round(&mut self, (x, y): (i64, i64)) {
        for cy in y - 1..=y + 1 {
            for cx in x - 1..=x + 1 {
                let middle = (cx, cy) == (x, y);
                if let Some(cell) = self.cell_at(cx, cy)
                    && !stands(cell, middle)
                {
                    self.set_cell_at(cx, cy, Cell::Ground);
                }
                let at = (cx, cy);
                self.herbs.remove(&at);
                self.fruit.remove(&at);
                self.vegetables.remove(&at);
                self.fungi.remove(&at);
                self.tree_kinds.remove(&at);
                self.felled.remove(&at);
            }
        }
        self.furniture.retain(|piece| !piece.covers((x, y)));
    }

    /// The cell written at `(x, y)`, if it is on the level and has a letter.
    fn cell_at(&self, x: i64, y: i64) -> Option<Cell> {
        let (column, row) = self.place_of(x, y)?;
        let mark = self.cells.get(row)?.chars().nth(column)?;
        cell_of(mark, &self.legend)
    }

    fn set_cell_at(&mut self, x: i64, y: i64, cell: Cell) {
        let Some((column, row)) = self.place_of(x, y) else {
            return;
        };
        if let Some(text) = self.cells.get_mut(row) {
            *text = (text.chars().enumerate())
                .map(|(at, mark)| if at == column { cell_mark(cell) } else { mark })
                .collect();
        }
    }

    /// Where cell `(x, y)` is written: its column and row from 0.
    fn place_of(&self, x: i64, y: i64) -> Option<(usize, usize)> {
        let (min_x, min_y, width, height) = self.bounds;
        let inside = (min_x..min_x + width).contains(&x) && (min_y..min_y + height).contains(&y);
        inside.then(|| ((x - min_x) as usize, (y - min_y) as usize))
    }
}

/// Whether a cell may stay as it is under stairs (`middle`) or round them.
fn stands(cell: Cell, middle: bool) -> bool {
    if !middle {
        return cell != Cell::Tree && !cell.is_liquid();
    }
    let way = matches!(cell, Cell::Door | Cell::FieldGate | Cell::WorldGate);
    cell.is_walkable() && !way && !cell.is_wadeable()
}
