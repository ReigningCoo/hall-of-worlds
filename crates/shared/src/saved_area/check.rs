//! Checking a Saved Area before it is loaded: every fault, each said where.

use super::{AreaError, SavedArea, SavedLevel};
use crate::site::{Exit, SiteLevel};

impl SavedArea {
    /// Every fault found, empty when it can be loaded: cells that don't fit
    /// the bounds or have no cell's letter, heights that don't fit, rooms,
    /// stairs, the entrance or mobs off the level, stairs or the entrance
    /// where no one can stand, stairs to a level that doesn't lead back, and
    /// no way out from level 0.
    pub fn check(&self) -> Vec<AreaError> {
        let mut faults = Vec::new();
        if !self.name.is_empty() && !Self::is_good_name(&self.name) {
            let what = format!(
                "\"{}\" isn't a good name: letters, digits, - and _",
                self.name
            );
            faults.push(AreaError::area(what));
        }
        if self.levels.is_empty() {
            faults.push(AreaError::area("it has no levels"));
        }
        for (index, saved) in self.levels.iter().enumerate() {
            if let Err(fault) = saved.check_size(index) {
                faults.push(fault);
                continue;
            }
            match saved.site_level(index) {
                Ok(site_level) => self.check_level(index, saved, &site_level, &mut faults),
                Err(fault) => faults.push(fault),
            }
            if let Err(fault) = saved.relief(index) {
                faults.push(fault);
            }
        }
        faults
    }

    fn check_level(
        &self,
        index: usize,
        saved: &SavedLevel,
        site_level: &SiteLevel,
        faults: &mut Vec<AreaError>,
    ) {
        let place = Place { index, saved };
        for (room, runs) in &saved.rooms {
            for &(x, y, length) in runs {
                let last = x.saturating_add(length.saturating_sub(1));
                if length < 1 || !place.contains(x, y) || !place.contains(last, y) {
                    faults.push(place.fault(x, y, format!("room {room}'s run goes off the level")));
                }
            }
        }
        for stairs in &site_level.stairs {
            place.standing(stairs.x, stairs.y, "stairs", faults);
            if let Exit::Level(to) = stairs.to {
                let back = self.levels.get(to as usize).is_some_and(|other| {
                    other
                        .stairs
                        .iter()
                        .any(|s| s.to == Exit::Level(index as u32))
                });
                if !back {
                    let what = format!("stairs to level {to}, which has none back");
                    faults.push(place.fault(stairs.x, stairs.y, what));
                }
            }
        }
        if let Some((x, y)) = site_level.entrance {
            place.standing(x, y, "the entrance", faults);
        }
        for mob in &saved.mobs {
            let (x, y) = mob.spawn.position;
            if !place.contains(x, y) {
                let what = format!("a {:?} off the level", mob.spawn.kind);
                faults.push(place.fault(x, y, what));
            }
        }
        let way_out = site_level.entrance.is_some()
            || site_level.stairs.iter().any(|s| s.to == Exit::WorldMap);
        if index == 0 && !way_out {
            let what = "no way out: no entrance, and no stairs to the world map";
            faults.push(AreaError::level(index, what));
        }
    }
}

/// A level being checked, to say where a fault is.
struct Place<'a> {
    index: usize,
    saved: &'a SavedLevel,
}

impl Place<'_> {
    fn contains(&self, x: i64, y: i64) -> bool {
        let (min_x, min_y, width, height) = self.saved.bounds;
        (min_x..min_x + width).contains(&x) && (min_y..min_y + height).contains(&y)
    }

    /// A fault at cell `(x, y)`: its row and column when on the level.
    fn fault(&self, x: i64, y: i64, what: impl Into<String>) -> AreaError {
        let (min_x, min_y, _, _) = self.saved.bounds;
        let what = format!("{} at ({x}, {y})", what.into());
        match self.contains(x, y) {
            true => {
                let (row, column) = ((y - min_y + 1) as usize, (x - min_x + 1) as usize);
                AreaError::at(self.index, row, column, what)
            }
            false => AreaError::level(self.index, what),
        }
    }

    /// Checks that `what` at `(x, y)` is on a cell someone can stand on.
    fn standing(&self, x: i64, y: i64, what: &str, faults: &mut Vec<AreaError>) {
        if !self.contains(x, y) {
            faults.push(self.fault(x, y, format!("{what} off the level")));
            return;
        }
        let (min_x, min_y, _, _) = self.saved.bounds;
        let row = &self.saved.cells[(y - min_y) as usize];
        let mark = row.chars().nth((x - min_x) as usize);
        let cell = mark.and_then(|m| super::legend::cell_of(m, &self.saved.legend));
        if !cell.is_some_and(|cell| cell.is_walkable()) {
            faults.push(self.fault(x, y, format!("{what} on a cell no one can stand on")));
        }
    }
}
