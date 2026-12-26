//! What a breath fills: a cone from a mouth, as far as walls let it.

use crate::combat::Body;
use crate::creature::Size;
use crate::dungeon::{Level, walls_are_clear};
use crate::facing::{Heading, UNIT};
use crate::relief::Relief;
use crate::spell::{ahead, wall_stop};
use crate::spot::{CELL_SPAN, Spot};

use super::{Aim, Breather, Mouth, Way};

/// How many lines across the cone `Cone::ends` gives, edge to edge.
pub const ENDS: usize = 9;

/// A breath's cone, from where the mouth is as it comes out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cone {
    pub mouth: Mouth,
    pub way: Way,
    pub heading: Heading,
    pub reach: u64,
    pub half: u16,
}

impl Cone {
    /// What `body` breathing as `breather`, aimed so, fills.
    pub fn of(body: &Body, aim: &Aim, breather: &Breather) -> Self {
        Self {
            mouth: Mouth::of(body, aim.heading, 0),
            way: aim.way,
            heading: aim.heading,
            reach: breather.reach,
            half: breather.half,
        }
    }

    /// Whether `body` stands in it, by its middle, with no wall between.
    pub fn catches(&self, level: &Level, body: &Body) -> bool {
        self.holds(body.at, body.height) && walls_are_clear(level, self.mouth.at, body.at)
    }

    /// Whether a place is within its reach and its width.
    fn holds(&self, at: Spot, height: i32) -> bool {
        let (x, y) = (
            i128::from(at.x - self.mouth.at.x),
            i128::from(at.y - self.mouth.at.y),
        );
        let z = i128::from(height) - i128::from(self.mouth.height);
        let apart = x * x + y * y + z * z;
        if apart > i128::from(self.reach).pow(2) {
            return false;
        }
        // The angle off its way, by its cosine: no square roots.
        let along =
            x * i128::from(self.way.x) + y * i128::from(self.way.y) + z * i128::from(self.way.z);
        let least = i128::from(Heading(self.half).unit().0);
        apart == 0 || (along > 0 && along * along >= least * least * apart)
    }

    /// The cells it reaches, by their middles, with those its lines end in (a
    /// fireplace against a wall), in order.
    pub fn cells(&self, level: &Level, relief: Option<&Relief>) -> Vec<(i64, i64)> {
        let (x, y) = self.mouth.at.cell();
        let far = self.reach as i64 / CELL_SPAN + 1;
        let mut cells: Vec<(i64, i64)> = (-far..=far)
            .flat_map(|dy| (-far..=far).map(move |dx| (x + dx, y + dy)))
            .filter(|&cell| {
                let body = Body::on(relief, Spot::middle_of(cell), Size::Tiny);
                self.catches(level, &body)
            })
            .collect();
        cells.extend(self.ends(level).iter().map(|end| end.cell()));
        cells.sort_unstable();
        cells.dedup();
        cells
    }

    /// Where `ENDS` lines spread across it stop, at a wall or its full reach:
    /// what it is drawn by.
    pub fn ends(&self, level: &Level) -> Vec<Spot> {
        let flat = self.reach * self.way.flat() as u64 / UNIT as u64;
        let step = i32::from(self.half) * 2 / (ENDS as i32 - 1);
        (0..ENDS as i32)
            .map(|n| self.heading.turned(n * step - i32::from(self.half)))
            .map(|heading| wall_stop(level, self.mouth.at, ahead(self.mouth.at, heading, flat)))
            .collect()
    }
}
