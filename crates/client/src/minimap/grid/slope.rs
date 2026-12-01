//! Hill shading on the grid maps (owner's decision, as the world map's): each
//! cell's ground colour lighter or darker by how its cell slopes, one shade a
//! cell, from the heights of its four corners as the views draw them.

use shared::dungeon::{Cell, Level};

use super::CellLook;
use crate::common::DrawnGround;
use crate::minimap::shade::{Light, Slope};

/// How much steeper the grid maps' slopes look than they are, for the owner
/// to tune: slopes here are in cells of height a cell, a different scale from
/// the world map's. A surface height unit is 4 elevations of 16 sixteenths of
/// 30 units, 8 cells high, over a world point of 16 cells, so the same land
/// slopes half as much in cells a cell: twice the world map's 6 shades it
/// alike.
pub const GRID_RELIEF_EXAGGERATION: f32 = 12.0;

/// The ground the shown level is drawn on, and the light for this drawing.
/// Only the player's own level has its ground known (`DrawnGround`), so
/// another floor shown on the full map has none and stays flat.
#[derive(Clone, Copy)]
pub struct Shading<'a> {
    pub ground: &'a DrawnGround,
    pub light: Light,
}

impl Shading<'_> {
    /// How cell `(x, y)` slopes, in cells of height a cell: east from the
    /// average of its west corners to its east ones, south likewise.
    pub fn slope(&self, x: i64, y: i64) -> Slope {
        if !self.ground.slopes() || !self.ground.covers(x, y) {
            return [0.0, 0.0];
        }
        let corner = |x, y| self.ground.corner(x, y);
        let (nw, ne) = (corner(x, y), corner(x + 1, y));
        let (sw, se) = (corner(x, y + 1), corner(x + 1, y + 1));
        [(ne + se - nw - sw) / 2.0, (sw + se - nw - ne) / 2.0]
    }

    /// A colour on cell `(x, y)` shaded by its slope.
    pub fn colour(&self, colour: [u8; 3], x: i64, y: i64) -> [u8; 3] {
        self.light
            .shade_by(colour, self.slope(x, y), GRID_RELIEF_EXAGGERATION)
    }

    /// Cell `(x, y)`'s look with its ground shaded: walkable ground, and a
    /// wall's cut corners in the shade of the cell they open onto. Water,
    /// ice, lava and holes stay flat, as the world map's sea does, and walls,
    /// doors, windows and signs keep their ink.
    pub fn look(&self, look: CellLook, level: &Level, x: i64, y: i64) -> CellLook {
        let shaded = |colour: [u8; 3], x: i64, y: i64| {
            if stays_flat(level.cell(x, y)) {
                colour
            } else {
                self.colour(colour, x, y)
            }
        };
        match look {
            CellLook::Floor(colour) => CellLook::Floor(shaded(colour, x, y)),
            CellLook::Wall(mut sides) => {
                // The cell beside the corner, east or west, as `look_of` took
                // its colour from.
                let beside = [1, 1, -1, -1];
                for (cut, dx) in sides.cut.iter_mut().zip(beside) {
                    *cut = cut.map(|colour| shaded(colour, x + dx, y));
                }
                CellLook::Wall(sides)
            }
            look => look,
        }
    }
}

/// Grounds whose colour is never shaded: still water and what isn't ground.
fn stays_flat(cell: Cell) -> bool {
    matches!(
        cell,
        Cell::Water | Cell::Shallows | Cell::Ice | Cell::Lava | Cell::Hole
    )
}

#[cfg(test)]
mod tests;
