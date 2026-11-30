//! A shot or throw in flight (ranged weapons plan PR 4): a physical thing
//! going the way it left in (`deviate`), as spell missiles do (`spell`'s
//! `flight.rs`, sharing its lines): worked out once as it leaves, then flown
//! a stretch at a time (`Flight::meets`), stopping at the first creature in
//! its way, a wall, or where its momentum is spent and it falls to the floor.
//! Where it stopped it lies, to be picked up (by the server, PR 5).

use serde::{Deserialize, Serialize};

use super::Launch;
use crate::combat::Body;
use crate::dungeon::Level;
use crate::facing::Heading;
use crate::spell::line::{ahead, entry_along, wall_stop};
use crate::spot::Spot;

/// What stops a flight that meets nobody.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ending {
    /// A wall (or a closed door) in the way: a hard hit.
    Wall,
    /// Its momentum spent, falling to the floor.
    Floor,
    /// Coming back to its thrower's hands (a boomerang, a line pulled in,
    /// PR 7): it neither drops nor strikes anything.
    Back,
}

/// One flight's way: from where it left to where it stops if it meets
/// nobody.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flight {
    pub from: Spot,
    pub to: Spot,
    /// The ground's height where it left, in units.
    pub height: i32,
    pub heading: Heading,
    /// Units from `from` to `to`.
    pub length: u64,
    /// Units a second.
    pub speed: u64,
    pub ending: Ending,
}

impl Flight {
    /// A flight leaving `from` (on ground `height` units high) going
    /// `heading` with `launch`, at most `cap` units (a flu-flu's short
    /// flight), stopped by the first wall.
    pub fn new(
        level: &Level,
        (from, height): (Spot, i32),
        heading: Heading,
        launch: &Launch,
        cap: Option<u64>,
    ) -> Self {
        let range = cap.map_or(launch.range(), |cap| cap.min(launch.range()));
        let end = ahead(from, heading, range);
        let to = wall_stop(level, from, end);
        Self {
            from,
            to,
            height,
            heading,
            length: from.distance(to),
            speed: launch.units_per_second(),
            ending: if to == end {
                Ending::Floor
            } else {
                Ending::Wall
            },
        }
    }

    /// How long the whole way takes, in milliseconds.
    pub fn millis(&self) -> u64 {
        self.length * 1000 / self.speed.max(1)
    }

    /// How far along it is `millis` after leaving, in units, at most its
    /// length.
    pub fn along_after(&self, millis: u64) -> u64 {
        (millis.saturating_mul(self.speed) / 1000).min(self.length)
    }

    /// The spot `along` units from `from`.
    pub fn at(&self, along: u64) -> Spot {
        if self.length == 0 {
            return self.from;
        }
        let (along, length) = (along.min(self.length) as i128, self.length as i128);
        let part = |d: i64| (i128::from(d) * along / length) as i64;
        self.from
            .offset(part(self.to.x - self.from.x), part(self.to.y - self.from.y))
    }

    /// The first of `bodies` (never `except`, the shooter) whose circle it
    /// meets flying from `start` to `end` units along: how far along, and its
    /// place in `bodies`. Anyone in the way is hit, friend or foe.
    pub fn meets(
        &self,
        (start, end): (u64, u64),
        bodies: &[Body],
        except: Option<usize>,
    ) -> Option<(u64, usize)> {
        let (from, to) = (self.at(start), self.at(end));
        (bodies.iter().enumerate())
            .filter(|(index, _)| Some(*index) != except)
            .filter_map(|(index, body)| {
                let radius = body.size.radius().unsigned_abs();
                entry_along(from, to, body.at, radius).map(|along| (start + along, index))
            })
            .min()
    }

    /// The whole flight at once: the first of `bodies` it meets, if any.
    pub fn first_met(&self, bodies: &[Body], except: Option<usize>) -> Option<(u64, usize)> {
        self.meets((0, self.length), bodies, except)
    }
}

/// A flu-flu's heavy fletching stops it within about 30 m, in units.
pub const FLU_FLU_UNITS: u64 = 30_000 / crate::combat::MM_PER_UNIT as u64;

impl super::AmmoForm {
    /// The furthest it flies whatever sends it, if less than its momentum
    /// would take it: a flu-flu's.
    pub fn range_cap(&self) -> Option<u64> {
        (self.make.head == Some(super::Head::FluFlu)).then_some(FLU_FLU_UNITS)
    }
}
