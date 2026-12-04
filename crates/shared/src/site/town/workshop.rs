//! Potters and glassworks (glass and pottery plan PR 1, owner 2026-12-01):
//! fitted in as millers are, once the town is finished and after its mills,
//! each from its own seed (`derive("potter")`, `derive("glassworks")`), where
//! a square of bare ground with a ring of two round it is free
//! (`square_spots`; a mill's ring of one stays bare),
//! its door towards the nearest road, added at the end of the buildings so
//! the others keep their ids. If nothing fits, the town has none. A potter
//! in villages and larger, a glassworks in towns and cities.

use super::super::grid::roll;
use super::{Block, BuildingKind, Placed, Town, TownBuilding};
use crate::dungeon::Cell;
use crate::rng::Seed;

/// The fewest buildings a town aims for to try for a potter (a village's
/// least) and a glassworks (a town's least).
const POTTER_FROM: i64 = 9;
const GLASSWORKS_FROM: i64 = 26;

/// A potter's workshop's side and a glassworks', in cells: square, plain.
const POTTER_SIZE: i64 = 5;
const GLASSWORKS_SIZE: i64 = 7;

/// How many potters and glassworks a town tries to fit in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Workshops {
    potters: u8,
    glassworks: u8,
}

impl Workshops {
    /// None: towns saved before them.
    pub(super) const NONE: Self = Self {
        potters: 0,
        glassworks: 0,
    };

    /// A town of `target` buildings': a potter from a village up, a
    /// glassworks from a town up.
    pub(super) fn for_size(target: i64) -> Self {
        Self {
            potters: u8::from(target >= POTTER_FROM),
            glassworks: u8::from(target >= GLASSWORKS_FROM),
        }
    }
}

impl Town {
    /// Puts in the potters, then the glassworks, the plan asks for and fit,
    /// at the end of `buildings`.
    pub(super) fn add_workshops(&mut self, buildings: &mut Vec<TownBuilding>, area: Block) {
        let Workshops {
            potters,
            glassworks,
        } = self.workshops;
        let wanted = [
            (BuildingKind::Potter, potters, POTTER_SIZE, "potter"),
            (
                BuildingKind::Glassworks,
                glassworks,
                GLASSWORKS_SIZE,
                "glassworks",
            ),
        ];
        for (kind, count, side, purpose) in wanted {
            let mut rng = Seed::new(self.seed.derive(purpose).at(&[1])).rng();
            for _ in 0..count {
                // Two cells of ring, so a mill's own ring stays bare.
                let spots = self.square_spots(area, side, 2);
                if spots.is_empty() {
                    break;
                }
                let spot = spots[roll(&mut rng, 0, spots.len() as i64 - 1) as usize];
                let mut cells = Vec::new();
                for y in spot.y..spot.y + side {
                    for x in spot.x..spot.x + side {
                        self.level.set(x, y, Cell::Wall);
                        cells.push((x, y));
                    }
                }
                let placed = Placed {
                    cells,
                    door: spot.door,
                    faces: spot.faces,
                    on_road: true,
                };
                let index = buildings.len();
                buildings.push(self.make_building(index, &placed, kind));
            }
        }
    }
}
