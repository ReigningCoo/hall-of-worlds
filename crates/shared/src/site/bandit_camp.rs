//! Bandit camps (Bestiary plan PR 4, owner's design): one outside level, a
//! clearing of bare ground with a campfire in the middle, round tents of
//! cloth about it, each a room with its door facing the fire, and crates and
//! sacks lying about between them. No stockade.

use super::SiteLevel;
use super::grid::roll;
use crate::dungeon::{Cell, Level, RoomId};
use crate::rng::{Rng, Seed};

mod clutter;
mod tent;

use tent::Tent;

/// Options for the bandit camp generator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampOptions {
    /// The level's side, inclusive.
    pub size: (i64, i64),
    /// How many tents are tried for, and their radii, inclusive.
    pub tents: (i64, i64),
    pub radius: (i64, i64),
    /// How many piles of crates and sacks are tried for, inclusive.
    pub clutter: (i64, i64),
}

/// How far round the fire is kept clear, in cells each way.
const FIRE_CLEAR: i64 = 2;

/// Places tried for each tent.
const TRIES: u32 = 24;

/// A camp's plan: its one level, made at once, and where its fire burns.
#[derive(Clone, Debug)]
pub struct Plan {
    ground: SiteLevel,
    fire: (i64, i64),
}

impl Plan {
    pub fn new(options: &CampOptions, seed: Seed) -> Self {
        let (ground, fire) = lay_out(options, seed);
        Self { ground, fire }
    }

    pub fn level(&self) -> SiteLevel {
        self.ground.clone()
    }

    /// The campfire's cell, which the camp's bandits keep burning.
    pub fn fire(&self) -> (i64, i64) {
        self.fire
    }

    /// How many tents it has, for its look from the world map.
    pub fn tents(&self) -> u8 {
        let level = &self.ground.level;
        let (_, _, width, height) = level.bounds();
        let mut rooms: Vec<RoomId> = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .filter_map(|(x, y)| level.room(x, y))
            .collect();
        rooms.sort();
        rooms.dedup();
        rooms.len() as u8
    }
}

fn lay_out(options: &CampOptions, seed: Seed) -> (SiteLevel, (i64, i64)) {
    let mut rng = seed.derive("bandit camp").rng();
    let side = roll(&mut rng, options.size.0, options.size.1);
    let wanted = roll(&mut rng, options.tents.0, options.tents.1);
    let mut level = Level::new(0, 0, side, side);
    for y in 0..side {
        for x in 0..side {
            level.set(x, y, Cell::Ground);
        }
    }
    let fire = (side / 2, side / 2);
    let entrance = (side / 2, side - 1);
    let mut tents: Vec<Tent> = Vec::new();
    for index in 0..wanted {
        if let Some(tent) = place_tent(&mut rng, options, side, fire, &tents, index, wanted) {
            tents.push(tent);
        }
    }
    for (number, tent) in tents.iter().enumerate() {
        tent.build(&mut level, RoomId(number as u16 + 1), fire);
    }
    let piles = roll(&mut rng, options.clutter.0, options.clutter.1);
    clutter::scatter(&mut level, &mut rng, piles, fire, entrance);
    let ground = SiteLevel {
        level,
        stairs: Vec::new(),
        entrance: Some(entrance),
        buildings: Vec::new(),
        fields: Vec::new(),
        walls: Vec::new(),
    };
    (ground, fire)
}

/// A tent somewhere round the fire, its share of the circle round it, clear
/// of the fire, the way in, the level's edge and the other tents by a cell.
fn place_tent(
    rng: &mut Rng,
    options: &CampOptions,
    side: i64,
    fire: (i64, i64),
    tents: &[Tent],
    index: i64,
    of: i64,
) -> Option<Tent> {
    let radius = roll(rng, options.radius.0, options.radius.1);
    (0..TRIES).find_map(|_| {
        // An eighth of a turn for each share, in whole numbers: a point on
        // the square round the fire, walked round its edge.
        let reach = roll(rng, FIRE_CLEAR + radius + 2, side / 2 - radius - 2);
        let along = (index * 8 * reach) / of + roll(rng, 0, reach);
        let centre = on_square(fire, reach, along);
        let tent = Tent { centre, radius };
        let inside = tent.min().0 >= 1
            && tent.min().1 >= 1
            && tent.max().0 < side - 1
            && tent.max().1 < side - 3;
        let apart = tents.iter().all(|other| tent.apart_from(other));
        (inside && apart).then_some(tent)
    })
}

/// The point `along` cells round the edge of the square of half-side `reach`
/// round `centre`, from its north-west corner clockwise.
fn on_square(centre: (i64, i64), reach: i64, along: i64) -> (i64, i64) {
    let side = 2 * reach;
    let along = along.rem_euclid(4 * side);
    let (x, y) = match along / side {
        0 => (along, 0),
        1 => (side, along - side),
        2 => (3 * side - along, side),
        _ => (0, 4 * side - along),
    };
    (centre.0 - reach + x, centre.1 - reach + y)
}

#[cfg(test)]
mod tests;
