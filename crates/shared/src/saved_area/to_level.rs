//! A `SavedLevel` made into a level again, exactly as it was written down.

use super::heights::relief_of;
use super::legend::cell_of;
use super::rooms::set_rooms;
use super::{AreaError, SavedLevel};
use crate::dungeon::Level;
use crate::relief::Relief;
use crate::site::SiteLevel;

impl SavedLevel {
    /// The level as stored. Faults in its cells (rows of the wrong length,
    /// letters with no cell) name level `index`, the row and the column.
    pub fn site_level(&self, index: usize) -> Result<SiteLevel, AreaError> {
        let level = self.level(index)?;
        Ok(SiteLevel {
            level,
            stairs: self.stairs.clone(),
            entrance: self.entrance,
            buildings: self.buildings.clone(),
            fields: self.fields.clone(),
            walls: self.walls.clone(),
        })
    }

    /// The ground's heights, if they were written (none for flat ground).
    pub fn relief(&self, index: usize) -> Result<Option<Relief>, AreaError> {
        self.check_size(index)?;
        self.heights
            .as_ref()
            .map(|rows| relief_of(index, self.bounds, rows))
            .transpose()
    }

    fn level(&self, index: usize) -> Result<Level, AreaError> {
        self.check_size(index)?;
        let (min_x, min_y, width, height) = self.bounds;
        let mut level = Level::new(min_x, min_y, width, height);
        self.set_cells(index, &mut level)?;
        set_rooms(&mut level, &self.rooms);
        level.set_natural_walls(self.natural_walls);
        // Locking closes a door, so swings go after locks to stay as written.
        for &(x, y) in &self.locked {
            level.set_locked(x, y, true);
        }
        for (&(x, y), &swing) in &self.swings {
            level.set_swing(x, y, swing);
        }
        for &piece in &self.furniture {
            level.place_furniture(piece);
        }
        for &decor in &self.decor {
            level.place_decor(decor);
        }
        self.set_plants(&mut level);
        Ok(level)
    }

    /// Whether the rows of cells are what the bounds say, before a level that
    /// size is made: the file may say anything.
    pub(super) fn check_size(&self, index: usize) -> Result<(), AreaError> {
        let (min_x, min_y, width, height) = self.bounds;
        if width < 1 || height < 1 {
            let what = format!("its bounds are {width} × {height} cells");
            return Err(AreaError::level(index, what));
        }
        if min_x.checked_add(width).is_none() || min_y.checked_add(height).is_none() {
            let what = format!("its bounds start too far out, at ({min_x}, {min_y})");
            return Err(AreaError::level(index, what));
        }
        if self.cells.len() != height as usize {
            let what = format!("{} rows of cells, not {height}", self.cells.len());
            return Err(AreaError::level(index, what));
        }
        for (row, text) in self.cells.iter().enumerate() {
            let length = text.chars().count();
            if length != width as usize {
                let what = format!("{length} cells in the row, not {width}");
                return Err(AreaError::at(
                    index,
                    row + 1,
                    length.min(width as usize) + 1,
                    what,
                ));
            }
        }
        Ok(())
    }

    /// Sets every cell, once the size is known to fit (`check_size`).
    fn set_cells(&self, index: usize, level: &mut Level) -> Result<(), AreaError> {
        let (min_x, min_y, _, _) = self.bounds;
        for (row, text) in self.cells.iter().enumerate() {
            for (column, mark) in text.chars().enumerate() {
                let Some(cell) = cell_of(mark, &self.legend) else {
                    let what = format!("'{mark}' is no cell's letter");
                    return Err(AreaError::at(index, row + 1, column + 1, what));
                };
                level.set(min_x + column as i64, min_y + row as i64, cell);
            }
        }
        Ok(())
    }

    fn set_plants(&self, level: &mut Level) {
        for (&(x, y), patch) in &self.herbs {
            level.set_herb(x, y, patch.clone());
        }
        for (&(x, y), plant) in &self.fruit {
            level.set_fruit(x, y, plant.clone());
        }
        for (&(x, y), plant) in &self.vegetables {
            level.set_vegetable(x, y, plant.clone());
        }
        for (&(x, y), patch) in &self.fungi {
            level.set_fungus(x, y, patch.clone());
        }
        for (&(x, y), &kind) in &self.tree_kinds {
            level.set_tree_kind(x, y, Some(kind));
        }
        for (&(x, y), &stage) in &self.felled {
            level.set_felled(x, y, Some(stage));
        }
    }
}
