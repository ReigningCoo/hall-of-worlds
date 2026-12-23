//! A bird's scaly shank below its feathered thigh, and its toes: three forwards and one
//! back, each arched to a claw, or joined by webs; a cock's spurs.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{Feet, Layout, Limb};

use super::super::{Shaped, Triangle, loft, point, skin};
use super::kinds::Kind;

const CLAWS: [u8; 3] = [58, 48, 42];

/// A left leg, and the same on the right.
pub(super) fn build(details: &mut Shaped, layout: &Layout, leg: &Limb) {
    let [Some(_), Some(lower), Some(shank), ..] = leg.bones else {
        return;
    };
    let joints: Vec<Vec3> = layout.joints(leg).into_iter().map(point).collect();
    let [knee, hock, ground] = [joints[1], joints[2], joints[3]];
    let legs = &Kind::of(layout).legs;
    // A chick's may round to nothing thick.
    let thick = (shank.radius as f32).max(leg.foot as f32 * 0.07) * legs.thick;
    let ankle = ground + Vec3::Y * thick * 1.5;
    let mut scaly = Vec::new();
    let from = knee.lerp(hock, skin::FEATHERED - 0.25);
    round(
        &mut scaly,
        6,
        &[
            (from, lower.end_radius as f32),
            (hock, thick * 1.35),
            (hock.lerp(ankle, 0.25), thick),
            (hock.lerp(ankle, 0.8), thick * 0.9),
            (ankle, thick * 1.25),
        ],
    );
    let mut claws = Vec::new();
    let foot = leg.foot as f32;
    let webbed = layout.parts.feet == Feet::Webbed;
    let toes = toes(foot, webbed).map(|way| Toe::of(ankle, ground, way, thick));
    for toe in &toes {
        toe.build(&mut scaly, &mut claws, thick, legs.claws);
    }
    if webbed {
        for pair in toes[..3].windows(2) {
            web(&mut scaly, ankle, &pair[0], &pair[1], thick);
        }
    }
    let spur = layout.parts.spurs as f32;
    if spur > 0.0 {
        let root = hock.lerp(ankle, 0.72);
        let tip = root + Vec3::new(-spur * 0.3, spur * 0.25, -spur - thick * 0.5);
        round(&mut claws, 5, &[(root, thick * 0.6), (tip, 1.0)]);
    }
    for (triangles, colour) in [(scaly, legs.colour), (claws, CLAWS)] {
        let mut piece = Shaped::default();
        piece.add_smooth(triangles);
        let mut both = Shaped::default();
        both.add_both(piece);
        details.add_painted(both, colour);
    }
}

/// Where each toe points and how long it is: three forwards, spread, and one back.
fn toes(foot: f32, webbed: bool) -> [Vec3; 4] {
    let (spread, hind) = if webbed { (0.5, 0.18) } else { (0.52, 0.42) };
    [
        Vec3::new(-spread, 0.0, 0.62) * foot,
        Vec3::new(0.05, 0.0, 0.86) * foot,
        Vec3::new(spread, 0.0, 0.62) * foot,
        Vec3::new(-0.05, 0.0, -hind) * foot,
    ]
}

/// A toe: where it leaves the ankle, its raised knuckle and its end on the ground.
struct Toe {
    root: Vec3,
    knuckle: Vec3,
    end: Vec3,
    way: Vec3,
}

impl Toe {
    fn of(ankle: Vec3, ground: Vec3, way: Vec3, thick: f32) -> Self {
        Toe {
            root: ankle,
            knuckle: ground + way * 0.45 + Vec3::Y * thick * 1.05,
            end: ground + way + Vec3::Y * thick * 0.5,
            way: way.normalize_or(Vec3::Z),
        }
    }

    fn build(&self, scaly: &mut Vec<Triangle>, claws: &mut Vec<Triangle>, thick: f32, long: f32) {
        round(
            scaly,
            5,
            &[
                (self.root, thick * 0.8),
                (self.knuckle, thick * 0.62),
                (self.end, thick * 0.45),
            ],
        );
        let tip = (self.end + self.way * thick * 1.7 * long).with_y(0.6);
        let over = self.end + self.way * thick * 0.8 * long + Vec3::Y * thick * 0.12 * long;
        round(
            claws,
            4,
            &[(self.end, thick * 0.4), (over, thick * 0.3), (tip, 0.5)],
        );
    }
}

/// The web between two toes, thin, its edge drawn in between their ends.
fn web(triangles: &mut Vec<Triangle>, ankle: Vec3, a: &Toe, b: &Toe, thick: f32) {
    let edge = (a.end + b.end) / 2.0;
    let edge = edge.lerp(ankle.with_y(edge.y), 0.14);
    let top = [ankle, a.knuckle, a.end, edge, b.end, b.knuckle];
    let under = top.map(|at| at.with_y((at.y - thick * 0.35).max(0.5)));
    for at in 1..top.len() - 1 {
        triangles.push([top[0], top[at], top[at + 1]]);
        triangles.push([under[0], under[at + 1], under[at]]);
    }
    for at in 2..4 {
        triangles.push([top[at], under[at], top[at + 1]]);
        triangles.push([under[at], under[at + 1], top[at + 1]]);
    }
}

/// A round length through these points, with few corners round it.
fn round(triangles: &mut Vec<Triangle>, corners: usize, path: &[(Vec3, f32)]) {
    let last = path.len() - 1;
    let rings: Vec<Vec<Vec3>> = (path.iter().enumerate())
        .map(|(at, (place, radius))| {
            let along = path[(at + 1).min(last)].0 - path[at.saturating_sub(1)].0;
            let along = along.normalize_or(Vec3::Y);
            let across = (Vec3::X - along * along.x).normalize_or(Vec3::Z);
            let other = along.cross(across);
            (0..corners)
                .map(|corner| {
                    let (sin, cos) = (corner as f32 / corners as f32 * TAU).sin_cos();
                    *place + (across * cos + other * sin) * *radius
                })
                .collect()
        })
        .collect();
    loft(triangles, &rings);
}
