//! The model being built, in millimetres: its triangles by what they are made of
//! (`Stuff`), and the shapes added to it. The picture's plane is x (across) and y
//! (along, up), with z towards the camera.

use bevy::prelude::*;
use std::f32::consts::TAU;

/// What each piece is made of, as one mesh (and one material) is made for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::item_art) enum Stuff {
    /// The weapon's main part: a bow's limbs, a crossbow's prod, a club.
    Main,
    /// Its second part: a crossbow's stock, a dart's shaft, a sling's pouch.
    Second,
    /// Bowstrings, cords and bindings.
    String,
    /// Iron fittings and heads.
    Metal,
    Leather,
    Feather,
    /// Lacquer, wraps and anything darker.
    Dark,
    /// Horn nocks, bone and anything paler.
    Light,
}

pub(in crate::item_art) const STUFFS: [Stuff; 8] = [
    Stuff::Main,
    Stuff::Second,
    Stuff::String,
    Stuff::Metal,
    Stuff::Leather,
    Stuff::Feather,
    Stuff::Dark,
    Stuff::Light,
];

pub(in crate::item_art) type Triangle = [Vec3; 3];

/// Sides of anything round.
const SIDES: usize = 8;

/// Triangles for each stuff, each kept facing the way it should.
#[derive(Default)]
pub(in crate::item_art) struct Model {
    pub(in crate::item_art) triangles: [Vec<Triangle>; STUFFS.len()],
}

impl Model {
    pub(in crate::item_art) fn face(&mut self, stuff: Stuff, [a, b, c]: Triangle, out: Vec3) {
        let forward = (b - a).cross(c - a).dot(out) >= 0.0;
        let triangle = if forward { [a, b, c] } else { [a, c, b] };
        self.triangles[stuff as usize].push(triangle);
    }

    /// Skin over rings of equally many points, with the ends closed.
    pub(in crate::item_art) fn loft(&mut self, stuff: Stuff, rings: &[Vec<Vec3>]) {
        let middle = |ring: &[Vec3]| ring.iter().copied().sum::<Vec3>() / ring.len() as f32;
        for pair in rings.windows(2) {
            let centre = (middle(&pair[0]) + middle(&pair[1])) / 2.0;
            let points = pair[0].len();
            for at in 0..points {
                let next = (at + 1) % points;
                let [a, b, c, d] = [pair[0][at], pair[0][next], pair[1][next], pair[1][at]];
                let out = (a + b + c + d) / 4.0 - centre;
                self.face(stuff, [a, b, c], out);
                self.face(stuff, [a, c, d], out);
            }
        }
        let (Some(first), Some(last)) = (rings.first(), rings.last()) else {
            return;
        };
        if rings.len() < 2 {
            return;
        }
        for (end, inner) in [(first, &rings[1]), (last, &rings[rings.len() - 2])] {
            let centre = middle(end);
            let out = centre - middle(inner);
            for at in 0..end.len() {
                let next = (at + 1) % end.len();
                self.face(stuff, [centre, end[at], end[next]], out);
            }
        }
    }

    /// Something round along a path: places and radii.
    pub(in crate::item_art) fn tube(&mut self, stuff: Stuff, path: &[(Vec3, f32)]) {
        let rings = rings_along(path, |radius, angle| {
            Vec2::new(angle.cos(), angle.sin()) * radius
        });
        self.loft(stuff, &rings);
    }

    /// The same along a path in the picture's plane.
    pub(in crate::item_art) fn rod(&mut self, stuff: Stuff, path: &[(Vec2, f32)]) {
        let path: Vec<(Vec3, f32)> = path.iter().map(|&(at, r)| (at.extend(0.0), r)).collect();
        self.tube(stuff, &path);
    }

    /// A straight round piece between two points.
    pub(in crate::item_art) fn bar(&mut self, stuff: Stuff, from: Vec3, to: Vec3, radius: f32) {
        self.tube(stuff, &[(from, radius), (to, radius)]);
    }

    /// A flat strip along a path in the picture's plane: places, its half
    /// thickness in the plane, and its half width towards the camera.
    pub(in crate::item_art) fn slab(&mut self, stuff: Stuff, path: &[(Vec2, f32, f32)]) {
        let points: Vec<Vec2> = path.iter().map(|&(at, ..)| at).collect();
        let rings = (0..path.len())
            .map(|at| {
                let (place, thick, wide) = path[at];
                let across = direction(&points, at).perp() * thick;
                [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
                    .map(|(a, z)| (place + across * a).extend(z * wide))
                    .to_vec()
            })
            .collect::<Vec<_>>();
        self.loft(stuff, &rings);
    }

    /// A ball, squashed by `scale`.
    pub(in crate::item_art) fn ball(&mut self, stuff: Stuff, centre: Vec3, scale: Vec3) {
        let rings: Vec<Vec<Vec3>> = (1..8)
            .map(|step| {
                let up = (step as f32 / 8.0 - 0.5) * std::f32::consts::PI;
                (0..SIDES)
                    .map(|side| {
                        let around = side as f32 / SIDES as f32 * TAU;
                        let point =
                            Vec3::new(up.cos() * around.cos(), up.sin(), up.cos() * around.sin());
                        centre + point * scale
                    })
                    .collect()
            })
            .collect();
        self.loft(stuff, &rings);
    }

    /// A box with these half sizes.
    pub(in crate::item_art) fn block(&mut self, stuff: Stuff, centre: Vec3, half: Vec3) {
        let ring = |y: f32| {
            [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
                .map(|(x, z)| centre + Vec3::new(x, y, z) * half)
                .to_vec()
        };
        self.loft(stuff, &[ring(-1.0), ring(1.0)]);
    }

    /// A ring round `centre` in the picture's plane (a coil, a chakram): its
    /// radius, and its cord's half width in the plane and towards the camera.
    pub(in crate::item_art) fn hoop(
        &mut self,
        stuff: Stuff,
        centre: Vec3,
        radius: f32,
        thick: f32,
        deep: f32,
    ) {
        let steps = 24;
        let mut rings: Vec<Vec<Vec3>> = (0..=steps)
            .map(|step| {
                let angle = step as f32 / steps as f32 * TAU;
                let out = Vec3::new(angle.cos(), angle.sin(), 0.0);
                (0..SIDES)
                    .map(|side| {
                        let a = side as f32 / SIDES as f32 * TAU;
                        centre + out * (radius + a.cos() * thick) + Vec3::Z * (a.sin() * deep)
                    })
                    .collect()
            })
            .collect();
        // Closed round: the last ring is the first, so no ends are needed.
        rings.pop();
        let first = rings[0].clone();
        rings.push(first);
        for pair in rings.windows(2) {
            let centre = (pair[0][0] + pair[1][0] + pair[0][4] + pair[1][4]) / 4.0;
            for at in 0..SIDES {
                let next = (at + 1) % SIDES;
                let [a, b, c, d] = [pair[0][at], pair[0][next], pair[1][next], pair[1][at]];
                let out = (a + b + c + d) / 4.0 - centre;
                self.face(stuff, [a, b, c], out);
                self.face(stuff, [a, c, d], out);
            }
        }
    }

    /// A flat plate from an outline in the picture's plane, `half` thick.
    pub(in crate::item_art) fn plate(&mut self, stuff: Stuff, outline: &[Vec2], half: f32) {
        let ring = |z: f32| outline.iter().map(|at| at.extend(z)).collect::<Vec<_>>();
        let (front, back) = (ring(half), ring(-half));
        let middle = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
        for at in 0..outline.len() {
            let next = (at + 1) % outline.len();
            let out = ((outline[at] + outline[next]) / 2.0 - middle).extend(0.0);
            self.face(stuff, [front[at], front[next], back[next]], out);
            self.face(stuff, [front[at], back[next], back[at]], out);
            let centre_front = middle.extend(half);
            let centre_back = middle.extend(-half);
            self.face(stuff, [centre_front, front[at], front[next]], Vec3::Z);
            self.face(stuff, [centre_back, back[at], back[next]], -Vec3::Z);
        }
    }

    /// A point: a cone from a round base to its tip.
    pub(in crate::item_art) fn cone(&mut self, stuff: Stuff, base: Vec3, tip: Vec3, radius: f32) {
        self.tube(stuff, &[(base, radius), (tip, 0.2)]);
    }
}

/// Which way a path goes at one of its points.
fn direction(points: &[Vec2], at: usize) -> Vec2 {
    let last = points.len().saturating_sub(1);
    (points[(at + 1).min(last)] - points[at.saturating_sub(1)]).normalize_or(Vec2::Y)
}

/// Rings of `SIDES` points along a path, each point from its radius and angle
/// round the path.
fn rings_along(path: &[(Vec3, f32)], round: impl Fn(f32, f32) -> Vec2) -> Vec<Vec<Vec3>> {
    let last = path.len().saturating_sub(1);
    (0..path.len())
        .map(|at| {
            let (place, radius) = path[at];
            let along =
                (path[(at + 1).min(last)].0 - path[at.saturating_sub(1)].0).normalize_or(Vec3::Y);
            let side = if along.z.abs() > 0.9 {
                Vec3::X
            } else {
                Vec3::Z
            };
            let first = along.cross(side).normalize();
            let second = along.cross(first);
            (0..SIDES)
                .map(|step| {
                    let offset = round(radius, step as f32 / SIDES as f32 * TAU);
                    place + first * offset.x + second * offset.y
                })
                .collect()
        })
        .collect()
}
