//! A shield's outline as points round its edge, in units of its half width
//! (x) and half height (y), up at +y: each `Outline` drawn as the research
//! shows it. Every outline can be seen whole from its centre, so the face is
//! made of rings shrunk towards it, and paint is kept inside by pulling a
//! point in along its own ray (`clamp`).

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use shared::shield::Outline;

/// Points round a smooth outline.
const AROUND: usize = 96;
/// The longest straight piece of edge left unbroken.
const STEP: f32 = 0.06;
/// Points along each curve of a pointed outline.
const CURVE: usize = 16;

/// An outline's points, in order round it, and the centre it is seen whole from.
#[derive(Clone, Debug)]
pub(in crate::item_art) struct Edge {
    pub points: Vec<Vec2>,
    pub centre: Vec2,
}

impl Edge {
    pub(in crate::item_art) fn of(outline: Outline) -> Self {
        let (corners, centre) = match outline {
            Outline::Round | Outline::Oval | Outline::LongOval => {
                return smooth(Vec2::new);
            }
            Outline::Square | Outline::Rectangle | Outline::CurvedRectangle => {
                return smooth(|c, s| Vec2::new(rounded(c, 6.0), rounded(s, 6.0)));
            }
            Outline::FigureOfEight => {
                return smooth(|c, s| Vec2::new(c * (1.0 - 0.38 * bump(s, 0.3)), s));
            }
            Outline::Notched => {
                return smooth(|c, s| Vec2::new(c * (1.0 - 0.42 * bump(s, 0.15)), s));
            }
            Outline::Adarga => return smooth(|c, s| Vec2::new(c, s * (1.0 - 0.3 * bump(c, 0.25)))),
            Outline::Leaf => return smooth(|c, s| Vec2::new(c * c.abs(), s)),
            Outline::Hourglass => {
                return smooth(|c, s| {
                    let y = rounded(s, 4.0);
                    Vec2::new(rounded(c, 4.0) * (1.0 - 0.35 * bump(y, 0.3)), y)
                });
            }
            Outline::Crescent => (crescent(), Vec2::new(0.0, -0.65)),
            Outline::Kite => (kite(), Vec2::new(0.0, 0.15)),
            Outline::FlatToppedKite => (flat_topped_kite(), Vec2::new(0.0, 0.2)),
            Outline::Heater => (heater(false), Vec2::new(0.0, 0.2)),
            Outline::Bouche => (heater(true), Vec2::new(0.0, 0.2)),
            Outline::Hungarian => (hungarian(), Vec2::ZERO),
            Outline::Hexagonal => (
                corners(&[
                    (1.0, 0.55),
                    (0.0, 1.0),
                    (-1.0, 0.55),
                    (-1.0, -0.55),
                    (0.0, -1.0),
                    (1.0, -0.55),
                ]),
                Vec2::ZERO,
            ),
            Outline::VShaped => (
                corners(&[
                    (1.0, 0.8),
                    (0.0, 1.0),
                    (-1.0, 0.8),
                    (-1.0, -0.8),
                    (0.0, -1.0),
                    (1.0, -0.8),
                ]),
                Vec2::ZERO,
            ),
            Outline::Pronged => (
                corners(&[
                    (1.0, 1.0),
                    (0.0, 0.72),
                    (-1.0, 1.0),
                    (-1.0, -1.0),
                    (0.0, -0.72),
                    (1.0, -1.0),
                ]),
                Vec2::ZERO,
            ),
            // A madu has no face: its horns are drawn on their own (`horns.rs`).
            Outline::Horns => return smooth(|c, s| Vec2::new(c * 0.2, s * 0.2)),
        };
        Self {
            points: subdivided(&corners),
            centre,
        }
    }

    /// How far it is from the centre to the edge going `way` (not zero).
    pub(in crate::item_art) fn reach(&self, way: Vec2) -> f32 {
        let way = way.normalize_or(Vec2::Y);
        let mut best: f32 = 0.0;
        for (at, &a) in self.points.iter().enumerate() {
            let b = self.points[(at + 1) % self.points.len()];
            let side = b - a;
            let across = way.perp_dot(side);
            if across.abs() < 1e-6 {
                continue;
            }
            let from = a - self.centre;
            let t = from.perp_dot(side) / across;
            let s = from.perp_dot(way) / across;
            if t > 0.0 && (-1e-4..=1.0 + 1e-4).contains(&s) {
                best = best.max(t);
            }
        }
        if best > 0.0 { best } else { 1.0 }
    }

    /// How far out a point is: 0 at the centre, 1 on the edge.
    pub(in crate::item_art) fn share(&self, point: Vec2) -> f32 {
        let from = point - self.centre;
        let length = from.length();
        if length < 1e-6 {
            return 0.0;
        }
        length / self.reach(from)
    }

    /// The point pulled in along its ray to at most `most` of the way out.
    pub(in crate::item_art) fn clamp(&self, point: Vec2, most: f32) -> Vec2 {
        let share = self.share(point);
        if share <= most {
            return point;
        }
        self.centre + (point - self.centre) * (most / share)
    }

    /// The point this share of the way out going `angle` round from +x.
    pub(in crate::item_art) fn out(&self, angle: f32, share: f32) -> Vec2 {
        let way = Vec2::from_angle(angle);
        self.centre + way * self.reach(way) * share
    }
}

/// A smooth outline from its point at each angle (by cosine and sine).
fn smooth(at: impl Fn(f32, f32) -> Vec2) -> Edge {
    let points = (0..AROUND)
        .map(|step| {
            let angle = step as f32 / AROUND as f32 * TAU;
            at(angle.cos(), angle.sin())
        })
        .collect();
    Edge {
        points,
        centre: Vec2::ZERO,
    }
}

/// A superellipse's coordinate: squarer the higher the power.
fn rounded(value: f32, power: f32) -> f32 {
    value.signum() * value.abs().powf(2.0 / power)
}

/// 1 at 0, falling away over about `width`.
fn bump(value: f32, width: f32) -> f32 {
    (-(value / width).powi(2)).exp()
}

fn corners(points: &[(f32, f32)]) -> Vec<Vec2> {
    points.iter().map(|&(x, y)| Vec2::new(x, y)).collect()
}

/// A quadratic curve from `a` to `b` pulled towards `pull`, without its end.
fn curve(a: Vec2, pull: Vec2, b: Vec2) -> Vec<Vec2> {
    (0..CURVE)
        .map(|step| {
            let t = step as f32 / CURVE as f32;
            a.lerp(pull, t).lerp(pull.lerp(b, t), t)
        })
        .collect()
}

/// An arc round `centre` from one angle to another, without its end.
fn arc(centre: Vec2, radius: Vec2, from: f32, to: f32) -> Vec<Vec2> {
    (0..CURVE)
        .map(|step| {
            let angle = from + (to - from) * step as f32 / CURVE as f32;
            centre + Vec2::new(angle.cos(), angle.sin()) * radius
        })
        .collect()
}

/// A pelta: a crescent with its horns up and a notch between them.
fn crescent() -> Vec<Vec2> {
    let mut points = arc(Vec2::new(0.0, -0.1), Vec2::new(1.0, 0.9), PI, TAU);
    points.extend(curve(
        Vec2::new(1.0, -0.1),
        Vec2::new(1.0, 0.6),
        Vec2::new(0.92, 1.0),
    ));
    let inner = (0..CURVE).map(|step| {
        let b = step as f32 / CURVE as f32 * PI;
        Vec2::new(0.92 * b.cos(), 1.0 - 0.75 * b.sin().powi(2))
    });
    points.extend(inner);
    points.extend(curve(
        Vec2::new(-0.92, 1.0),
        Vec2::new(-1.0, 0.6),
        Vec2::new(-1.0, -0.1),
    ));
    points
}

/// Round at the top, its sides drawn down to a point.
fn kite() -> Vec<Vec2> {
    let mut points = arc(Vec2::new(0.0, 0.45), Vec2::new(1.0, 0.55), 0.0, PI);
    points.extend(curve(
        Vec2::new(-1.0, 0.45),
        Vec2::new(-0.75, -0.3),
        Vec2::new(0.0, -1.0),
    ));
    points.extend(curve(
        Vec2::new(0.0, -1.0),
        Vec2::new(0.75, -0.3),
        Vec2::new(1.0, 0.45),
    ));
    points
}

fn flat_topped_kite() -> Vec<Vec2> {
    let mut points = corners(&[(1.0, 0.88), (0.9, 1.0), (-0.9, 1.0)]);
    points.extend(curve(
        Vec2::new(-1.0, 0.88),
        Vec2::new(-0.85, -0.4),
        Vec2::new(0.0, -1.0),
    ));
    points.extend(curve(
        Vec2::new(0.0, -1.0),
        Vec2::new(0.85, -0.4),
        Vec2::new(1.0, 0.88),
    ));
    points
}

/// Flat across the top, straight sides curving to a point; a bouche with a
/// notch in its upper right corner for a lance.
fn heater(bouche: bool) -> Vec<Vec2> {
    let mut points = if bouche {
        // A V cut into the corner, aimed at the middle.
        corners(&[(1.0, 0.1), (1.0, 0.68), (0.8, 0.8), (0.68, 1.0)])
    } else {
        corners(&[(1.0, 0.1), (1.0, 1.0)])
    };
    points.push(Vec2::new(-1.0, 1.0));
    points.extend(curve(
        Vec2::new(-1.0, 0.1),
        Vec2::new(-0.9, -0.65),
        Vec2::new(0.0, -1.0),
    ));
    points.extend(curve(
        Vec2::new(0.0, -1.0),
        Vec2::new(0.9, -0.65),
        Vec2::new(1.0, 0.1),
    ));
    points
}

/// Square below, its top sweeping up into a wing on the right.
fn hungarian() -> Vec<Vec2> {
    let mut points = corners(&[(1.0, 1.0)]);
    points.extend(curve(
        Vec2::new(1.0, 1.0),
        Vec2::new(0.0, 0.45),
        Vec2::new(-1.0, 0.55),
    ));
    points.extend(curve(
        Vec2::new(-1.0, 0.55),
        Vec2::new(-1.0, -1.0),
        Vec2::new(0.0, -1.0),
    ));
    points.extend(curve(
        Vec2::new(0.0, -1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(1.0, -0.2),
    ));
    points
}

/// The outline with no piece of edge longer than `STEP`.
fn subdivided(points: &[Vec2]) -> Vec<Vec2> {
    let mut out = Vec::new();
    for (at, &a) in points.iter().enumerate() {
        let b = points[(at + 1) % points.len()];
        let pieces = ((b - a).length() / STEP).ceil().max(1.0) as usize;
        out.extend((0..pieces).map(|step| a.lerp(b, step as f32 / pieces as f32)));
    }
    out.dedup_by(|a, b| a.distance(*b) < 1e-4);
    out
}
