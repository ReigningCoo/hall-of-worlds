//! Mills made smaller (owner, 2026-12-19): each 5 × 5 in the middle of the
//! 9 × 9 kept for it while the town was made (`miller.rs`), the ring round it
//! back to bare ground (the old mill's cells; its corners were already). Done last, so nothing else in the town moves, and no
//! new town version is needed: a mill only shrinks inside its old place.

use super::miller::{MILL_CORNER, MILL_KEPT, MILL_SIZE, mill_cells};
use super::{BuildingKind, Placed, Town, TownBuilding};
use crate::dungeon::{Cell, RoomId};

impl Town {
    /// Lays every mill out again at its own size, with its door in the
    /// middle of the same side, and the same looks, quality and trades.
    pub(super) fn shrink_mills(&mut self, buildings: &mut [TownBuilding]) {
        let inset = (MILL_KEPT - MILL_SIZE) / 2;
        for (index, spot) in std::mem::take(&mut self.mills) {
            for y in spot.y..spot.y + MILL_KEPT {
                for x in spot.x..spot.x + MILL_KEPT {
                    // Only the old mill's own: its rounded-off corners were
                    // bare, so something later may stand there.
                    if self.level.room(x, y) == Some(RoomId(index as u16)) {
                        self.level.set(x, y, Cell::Ground);
                        self.level.set_room(x, y, None);
                    }
                }
            }
            let (x, y) = (spot.x + inset, spot.y + inset);
            let cells = mill_cells(x, y, MILL_SIZE, MILL_CORNER);
            for &(cx, cy) in &cells {
                self.level.set(cx, cy, Cell::Wall);
            }
            let (dx, dy) = spot.faces;
            let door = (spot.door.0 - dx * inset, spot.door.1 - dy * inset);
            let placed = Placed {
                cells,
                door,
                faces: spot.faces,
                on_road: true,
            };
            buildings[index] = self.make_building(index, &placed, BuildingKind::Miller);
            // Its windows again, on its new walls, by the same rule.
            self.add_windows(std::slice::from_ref(&buildings[index]));
        }
    }
}
