//! Where a number starts over its token, so that several at once stay apart:
//! in columns side by side, and in one column the newer below the older.

use super::look::{LIFE, RISE, rise};

/// Where the columns stand, in widths of one: a pair by the middle, then a
/// pair outside them.
const COLUMNS: [f32; 4] = [0.5, -0.5, 1.5, -1.5];
/// How wide a column is, for "-123", and how far apart two numbers in one
/// are kept, in the interface's pixels.
pub(super) const COLUMN_WIDTH: f32 = 48.0;
pub(super) const ROW_HEIGHT: f32 = 24.0;
/// How far down a number may start: past this they go on each other rather
/// than down to the ground.
const LOWEST: f32 = 4.0 * ROW_HEIGHT;

/// Where a number starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    column: usize,
    /// How far under the usual height, in the interface's pixels.
    pub down: f32,
}

impl Place {
    /// How far to the side its column is, in columns' widths.
    pub fn side(self) -> f32 {
        COLUMNS[self.column]
    }

    /// The place for a number starting now over someone who has these numbers
    /// already, each with its age in seconds: the highest there is.
    /// `turn` changes which side is tried first, so one blow after another
    /// sways.
    pub fn free(taken: &[(Place, f32)], turn: usize) -> Self {
        let columns = (0..COLUMNS.len()).map(|column| column ^ (turn % 2));
        let places = columns.map(|column| Self {
            column,
            down: (taken.iter().filter(|(place, _)| place.column == column))
                .map(|(place, age)| place.down + ROW_HEIGHT - gained(*age))
                .fold(0.0, f32::max),
        });
        let mut best = Self {
            column: turn % 2,
            down: f32::INFINITY,
        };
        for place in places {
            if place.down < best.down {
                best = place;
            }
        }
        best.down = best.down.min(LOWEST);
        best
    }
}

/// How much higher than a number starting now, at the least, one this old
/// stays for as long as it shows: they slow as they rise, so the newer gains
/// on it until it goes.
fn gained(age: f32) -> f32 {
    RISE * (1.0 - rise(LIFE - age.clamp(0.0, LIFE)))
}

#[cfg(test)]
mod tests;
