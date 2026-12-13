//! Castes' bodies (mob combat abilities plan PR 12): a hive member's body is its
//! race's worker's reshaped by caste (`behaviour::Caste`), for looks only: a scout
//! leggy and slight with long antennae, a soldier big-headed with great mandibles,
//! a queen large with a swollen gaster. Its circle on levels is the server's
//! (`Caste::size`).

use super::beasts::{Beast, Plan};
use super::layout::Layout;
use super::taurs::Arthropod;
use crate::behaviour::Caste;
use crate::creature::CreatureKind;

/// `value` × `share` thousandths.
fn times(value: i32, share: i32) -> i32 {
    value * share / 1000
}

/// How a caste reshapes a worker, in thousandths: overall size, then the head,
/// mandibles, antennae, legs' reach, body's girth and gaster.
struct Shape {
    size: i32,
    head: i32,
    mandibles: i32,
    antennae: i32,
    reach: i32,
    girth: i32,
    gaster: i32,
}

const fn shape(caste: Caste) -> Shape {
    let same = Shape {
        size: 1000,
        head: 1000,
        mandibles: 1000,
        antennae: 1000,
        reach: 1000,
        girth: 1000,
        gaster: 1000,
    };
    match caste {
        Caste::Worker => same,
        Caste::Scout => Shape {
            size: 900,
            head: 900,
            mandibles: 800,
            antennae: 1400,
            reach: 1300,
            girth: 850,
            gaster: 800,
        },
        Caste::Soldier => Shape {
            size: 1150,
            head: 1600,
            mandibles: 1800,
            girth: 1100,
            ..same
        },
        Caste::Queen => Shape {
            size: 1450,
            head: 1100,
            girth: 1300,
            gaster: 2000,
            ..same
        },
    }
}

/// An arthropod reshaped.
fn reshaped(body: Arthropod, shape: &Shape) -> Arthropod {
    Arthropod {
        height: times(body.height, (shape.reach + 1000) / 2),
        barrel: (
            times(body.barrel.0, shape.girth),
            times(body.barrel.1, shape.girth),
        ),
        reach: times(body.reach, shape.reach),
        head: (
            times(body.head.0, shape.head),
            times(body.head.1, shape.head),
        ),
        ..body
    }
}

impl Layout {
    /// A hive member's body by its caste: its race's reshaped, at its race's usual
    /// size times the caste's. Any other kind's as `Layout::of`.
    pub fn of_caste(kind: CreatureKind, caste: Caste) -> Option<Layout> {
        let beast = Beast::of(kind)?;
        let Plan::Arthropod(body) = beast.plan else {
            return Layout::of(kind);
        };
        let shape = shape(caste);
        let mut parts = beast.parts;
        parts.mandibles = times(parts.mandibles, shape.mandibles);
        parts.antennae = times(parts.antennae, shape.antennae);
        parts.abdomen = times(parts.abdomen, shape.gaster);
        Some(reshaped(body, &shape).layout(parts).scaled(shape.size))
    }
}

#[cfg(test)]
mod tests;
