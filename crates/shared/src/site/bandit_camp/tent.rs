//! One round tent of a camp: a ring of cloth wall round its floor, a room,
//! its door on the side nearest the fire.

use crate::dungeon::{Cell, Level, RoomId};

/// Cells between two tents' walls, at least.
const GAP: i64 = 2;

/// A tent: its middle cell and radius in cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Tent {
    pub centre: (i64, i64),
    pub radius: i64,
}

impl Tent {
    pub fn min(&self) -> (i64, i64) {
        (self.centre.0 - self.radius, self.centre.1 - self.radius)
    }

    pub fn max(&self) -> (i64, i64) {
        (self.centre.0 + self.radius, self.centre.1 + self.radius)
    }

    /// Whether `(x, y)` is inside its wall or on it: a disc, a little
    /// rounder than the plain radius.
    fn holds(&self, (x, y): (i64, i64)) -> bool {
        let (dx, dy) = (x - self.centre.0, y - self.centre.1);
        dx * dx + dy * dy <= self.radius * self.radius + self.radius
    }

    /// Whether it keeps `GAP` cells from `other`.
    pub fn apart_from(&self, other: &Tent) -> bool {
        self.max().0 + GAP < other.min().0
            || other.max().0 + GAP < self.min().0
            || self.max().1 + GAP < other.min().1
            || other.max().1 + GAP < self.min().1
    }

    /// Its cells, walls and floor.
    fn cells(&self) -> impl Iterator<Item = (i64, i64)> + '_ {
        let (min, max) = (self.min(), self.max());
        (min.1..=max.1)
            .flat_map(move |y| (min.0..=max.0).map(move |x| (x, y)))
            .filter(|&cell| self.holds(cell))
    }

    /// Whether a cell of it is wall: one beside a cell outside it.
    fn is_rim(&self, (x, y): (i64, i64)) -> bool {
        STEPS.iter().any(|(dx, dy)| !self.holds((x + dx, y + dy)))
    }

    /// Sets it on the level as room `room`, its door facing `fire`.
    pub fn build(&self, level: &mut Level, room: RoomId, fire: (i64, i64)) {
        for cell in self.cells() {
            if self.is_rim(cell) {
                level.set(cell.0, cell.1, Cell::Wall);
            } else {
                level.set(cell.0, cell.1, Cell::Floor);
                level.set_room(cell.0, cell.1, Some(room));
            }
        }
        let door = self.door(fire);
        level.set(door.0, door.1, Cell::Door);
    }

    /// The wall cell nearest `fire` with floor straight in and ground
    /// straight out (a tent of radius 1 or more always has one each way).
    fn door(&self, fire: (i64, i64)) -> (i64, i64) {
        let distance = |(x, y): (i64, i64)| (x - fire.0).pow(2) + (y - fire.1).pow(2);
        self.cells()
            .filter(|&cell| self.is_rim(cell))
            .filter(|&(x, y)| {
                STEPS.iter().any(|(dx, dy)| {
                    let (inside, outside) = ((x - dx, y - dy), (x + dx, y + dy));
                    !self.holds(outside) && self.holds(inside) && !self.is_rim(inside)
                })
            })
            .min_by_key(|&cell| (distance(cell), cell))
            .expect("a round tent has a way in on every side")
    }
}

const STEPS: [(i64, i64); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
