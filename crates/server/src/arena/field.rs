//! The field: the largest open square of walkable cells on a site level,
//! found once, where the bots and mobs are set out facing each other.

use shared::dungeon::Level;

/// An open square: its top left cell and side, in cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Field {
    pub x: i64,
    pub y: i64,
    pub side: i64,
}

/// A field no smaller than this is enough.
pub(super) const ENOUGH: i64 = 16;

impl Field {
    /// The largest open square on `level`, if any (each cell's square is
    /// the smallest of its three neighbours' up and left, plus one).
    pub(super) fn largest(level: &Level) -> Option<Self> {
        let (min_x, min_y, width, height) = level.bounds();
        let (w, h) = (width as usize, height as usize);
        let mut sides = vec![0i64; w * h];
        let mut best: Option<Self> = None;
        for row in 0..h {
            for col in 0..w {
                let (x, y) = (min_x + col as i64, min_y + row as i64);
                if !level.is_walkable(x, y) {
                    continue;
                }
                let side = match (row, col) {
                    (0, _) | (_, 0) => 1,
                    _ => {
                        let up = sides[(row - 1) * w + col];
                        let left = sides[row * w + col - 1];
                        let both = sides[(row - 1) * w + col - 1];
                        up.min(left).min(both) + 1
                    }
                };
                sides[row * w + col] = side;
                if best.is_none_or(|best| side > best.side) {
                    best = Some(Self {
                        x: x - side + 1,
                        y: y - side + 1,
                        side,
                    });
                }
            }
        }
        best
    }

    /// Whether `cell` is on it.
    #[cfg(test)]
    pub(super) fn holds(&self, (x, y): (i64, i64)) -> bool {
        (self.x..self.x + self.side).contains(&x) && (self.y..self.y + self.side).contains(&y)
    }

    /// Where the `n`th of `of` stands along one side: the west edge for the
    /// bots (`east` false), the east for the mobs, two cells in, spread
    /// down the middle a cell or two apart.
    pub(super) fn place(&self, east: bool, n: usize, of: usize) -> (i64, i64) {
        let x = match east {
            false => self.x + 2,
            true => self.x + self.side - 3,
        };
        let gap = match of {
            0..=4 => 2,
            _ => 1,
        };
        let length = gap * (of.max(1) as i64 - 1);
        let top = self.y + (self.side - 1 - length) / 2;
        // Every other one a column further in, so a crowd isn't a wall.
        let inward = match (n % 2, east) {
            (1, false) => 1,
            (1, true) => -1,
            _ => 0,
        };
        (x + inward, top + gap * n as i64)
    }
}

#[cfg(test)]
mod tests;
