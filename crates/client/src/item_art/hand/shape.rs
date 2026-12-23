//! A hand's sizes as numbers to build with, and where its fingers and thumb are.

use bevy::prelude::*;
use shared::armour::hands::Hand;

use super::{Axes, Digit, Grip, across};

/// How far each finger bone leans in from the last, relaxed, and its share of the
/// finger.
const RELAXED: [(f32, f32); 3] = [(0.14, 0.46), (0.3, 0.3), (0.28, 0.24)];
/// Where a closed finger's joints are, as shares of its length round what is held.
const WRAPPED: [f32; 5] = [0.0, 0.28, 0.55, 0.8, 1.0];
/// Half as thick as what a closed hand is round, as a share of the hand's length.
const HANDLE: f32 = 0.072;
/// Where a handle crosses the hand, as a share of the palm.
const HELD_AT: f32 = 0.93;
/// How much of the fingers' length a mitten's bag is.
const BAG: f32 = 0.85;

pub(in crate::item_art) struct Shape {
    length: f32,
    pub(in crate::item_art) palm: f32,
    pub(in crate::item_art) breadth: f32,
    pub(in crate::item_art) thick: f32,
    pub(in crate::item_art) finger: f32,
    /// Each finger, from the thumb's side.
    pub(in crate::item_art) fingers: Vec<Digit>,
    pub(in crate::item_art) thumb: Digit,
    /// The line a mitten's bag is round, from the knuckles.
    pub(in crate::item_art) bag: Digit,
}

impl Shape {
    pub(in crate::item_art) fn of(hand: &Hand, axes: &Axes, grip: Grip) -> Self {
        let f = |mm: i32| mm as f32;
        let (length, palm, breadth, thick) = (
            f(hand.length),
            f(hand.palm),
            f(hand.breadth),
            f(hand.thickness),
        );
        let count = hand.fingers.max(1) as usize;
        let finger = breadth / (2.0 * count as f32) * 0.85;
        let reach = length - palm;
        let lines = Lines {
            axes,
            grip,
            palm,
            breadth,
            round: length * HANDLE + finger,
        };
        let fingers = (0..count)
            .map(|at| {
                let spread = if count == 1 {
                    0.0
                } else {
                    (breadth / 2.0 - finger * 1.1) * (1.0 - 2.0 * at as f32 / (count - 1) as f32)
                };
                // The middle finger longest, the little one shortest.
                let middle = (count - 1) as f32 * 0.33;
                let span = (count - 1).max(1) as f32;
                let long = 1.0 - 0.32 * (at as f32 - middle).abs() / span;
                lines.finger(spread, reach * long - finger * 0.5, at)
            })
            .collect();
        let root = axes.at(
            f(hand.thumb_from) + 12.0,
            -thick * 0.15,
            breadth / 2.0 - 4.0,
        );
        Self {
            length,
            palm,
            breadth,
            thick,
            finger,
            fingers,
            thumb: lines.thumb(root, f(hand.thumb)),
            bag: lines.finger(0.0, reach * BAG, 0),
        }
    }

    /// The middle of the hand this far down from the wrist, round the fingers past the
    /// knuckles, with the ways out of its back and forwards there.
    pub(in crate::item_art) fn frame(&self, axes: &Axes, down: f32) -> [Vec3; 3] {
        let past = down - self.palm;
        if past <= 0.0 {
            return [axes.at(down, 0.0, 0.0), axes.out, axes.forward];
        }
        let (middle, along) = self.bag.at(past);
        let (out, forward) = across(along, axes);
        [middle, out, forward]
    }

    /// The middle of what a closed hand is round.
    pub(in crate::item_art) fn held_at(&self, axes: &Axes) -> Vec3 {
        let round = self.length * HANDLE + self.finger;
        axes.at(self.palm * HELD_AT, -round, 0.0)
    }
}

/// What a hand's fingers and thumb are laid out by.
struct Lines<'a> {
    axes: &'a Axes,
    grip: Grip,
    palm: f32,
    breadth: f32,
    /// How far the middle of a closed finger is from the middle of what it is round.
    round: f32,
}

impl Lines<'_> {
    /// A finger from its knuckle, this far forwards of the hand's middle and this long;
    /// `at` counts from the thumb's side.
    fn finger(&self, spread: f32, long: f32, at: usize) -> Digit {
        let axes = self.axes;
        let root = axes.at(self.palm, 0.0, spread);
        match self.grip {
            Grip::Flat => Digit(vec![root, axes.at(self.palm + long, 0.0, spread * 0.92)]),
            Grip::Relaxed => {
                // The little finger curls most.
                let mut lean = 0.05 * at as f32;
                let mut line = vec![root];
                for (more, share) in RELAXED {
                    lean += more;
                    let way = axes.down * lean.cos() - axes.out * lean.sin();
                    let closer = axes.forward * spread * -0.08 * share;
                    line.push(line[line.len() - 1] + way * long * share + closer);
                }
                Digit(line)
            }
            Grip::Closed | Grip::Upright => {
                let turn = (long / self.round).min(3.7);
                let wrapped = WRAPPED.map(|share| {
                    let (sin, cos) = (turn * share).sin_cos();
                    let down = self.palm * HELD_AT + self.round * sin;
                    axes.at(
                        down,
                        self.round * (cos - 1.0),
                        spread * (1.0 - 0.08 * share),
                    )
                });
                Digit(wrapped.to_vec())
            }
        }
    }

    /// The thumb from its root: along the hand's edge, or across the closed fingers.
    fn thumb(&self, root: Vec3, long: f32) -> Digit {
        let axes = self.axes;
        let way = (axes.down * 0.8 + axes.forward * 0.45 - axes.out * 0.25).normalize();
        match self.grip {
            Grip::Flat => Digit(vec![root, root + way * long]),
            Grip::Relaxed => {
                let middle = root + way * long * 0.52;
                let on = (axes.down * 0.93 + axes.forward * 0.12 - axes.out * 0.3).normalize();
                Digit(vec![root, middle, middle + on * long * 0.48])
            }
            Grip::Closed | Grip::Upright => {
                let (palm, breadth, round) = (self.palm, self.breadth, self.round);
                let middle = axes.at(palm * 0.66, -round * 1.5, breadth * 0.47);
                let tip = axes.at(palm * 0.95, -round * 2.35, breadth * 0.24);
                Digit(vec![root, middle, tip])
            }
        }
    }
}
