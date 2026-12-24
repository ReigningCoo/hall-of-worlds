//! A sprawling leg below the skin: down from under the elbow or knee to a broad foot
//! turned out a little, its toes spread, each ending in a claw; a tortoise's straight
//! down to a round sole with nails round its front.

use bevy::prelude::*;
use shared::body::{Layout, Limb, Role, Side};

use super::super::details::on_both;
use super::super::ovals::{Oval, through};
use super::super::{Shaped, Skin, Triangle, point};
use super::kinds::{Is, Kind};

/// How far from the elbow or knee to the ankle the skin goes.
pub(in crate::item_art::body) const SKIN_TO: f32 = 0.62;
/// Where on the way this takes over, on the skin.
const LEAVES: [f32; 2] = [0.2, 0.42];
const CORNERS: usize = 8;

/// Whether a limb is a reptile's leg.
pub(in crate::item_art::body) fn is_leg(limb: &Limb) -> bool {
    matches!(limb.role, Role::Foreleg | Role::Hindleg) && limb.bones.iter().flatten().count() == 3
}

/// A left leg's joints and thicknesses.
struct Leg {
    bend: Vec3,
    ankle: Vec3,
    ground: Vec3,
    elbow: f32,
    thin: f32,
    foot: f32,
    /// The way the foot points.
    ahead: Vec3,
    toes: &'static [Toe],
}

/// Which way a toe points, in degrees out from the foot's own, and how long it is and
/// how far back it begins, in the foot's length.
type Toe = (f32, f32, f32);

const FINGERS: [Toe; 5] = [
    (-52.0, 0.36, 0.1),
    (-24.0, 0.46, 0.02),
    (2.0, 0.5, 0.0),
    (28.0, 0.46, 0.02),
    (58.0, 0.36, 0.1),
];
const TOES: [Toe; 4] = [
    (-34.0, 0.4, 0.08),
    (-10.0, 0.54, 0.0),
    (14.0, 0.58, 0.0),
    (42.0, 0.5, 0.08),
];

impl Leg {
    fn of(layout: &Layout, limb: &Limb) -> Self {
        let joints: Vec<Vec3> = layout.joints(limb).into_iter().map(point).collect();
        let hind = limb.role == Role::Hindleg;
        let bone = |at: usize| limb.bones[at].map_or(1.0, |bone| bone.end_radius as f32);
        let out = if hind { 32.0_f32 } else { 18.0 }.to_radians();
        Leg {
            bend: joints[1],
            ankle: joints[2],
            ground: joints[3].with_y(0.0),
            elbow: bone(0),
            thin: bone(1),
            foot: limb.foot as f32,
            ahead: Vec3::new(out.sin(), 0.0, out.cos()),
            toes: if hind { &TOES } else { &FINGERS },
        }
    }

    /// Ovals down the leg to above the foot.
    fn shank(&self, thin: f32) -> Vec<Oval> {
        let down = self.ankle - self.bend;
        let at = |share: f32, thick: f32| {
            Oval::new(
                self.bend.lerp(self.ankle, share),
                down,
                Vec3::Z,
                thick,
                thick,
            )
        };
        let [first, second] = LEAVES;
        vec![
            at(first, self.elbow).on_skin(),
            at(second, self.elbow * 0.9).on_skin(),
            at(0.72, self.thin * thin * 0.98),
        ]
    }

    /// A place on the foot: this far ahead and up, in its length.
    fn on(&self, ahead: f32, up: f32) -> Vec3 {
        self.ground + self.ahead * self.foot * ahead + Vec3::Y * self.foot * up
    }

    /// A lizard's foot, and its claws.
    fn clawed(&self, skin: Option<&Skin>) -> (Shaped, Vec<Triangle>) {
        let side = Vec3::Y.cross(self.ahead);
        let oval = |at: Vec3, along: Vec3, across: f32, high: f32| {
            Oval::new(at, along, along.cross(side), across, high)
        };
        let (foot, thin) = (self.foot, self.thin);
        let mut ovals = self.shank(1.0);
        ovals.extend([
            oval(
                self.ankle.lerp(self.on(0.02, 0.0), 0.25),
                self.ahead * 0.5 - Vec3::Y,
                thin * 1.05,
                thin,
            ),
            oval(
                self.on(0.12, 0.13),
                self.ahead - Vec3::Y * 0.5,
                (thin * 1.2).max(foot * 0.2),
                foot * 0.115,
            ),
            oval(self.on(0.34, 0.075), self.ahead, foot * 0.25, foot * 0.07),
            oval(self.on(0.46, 0.05), self.ahead, foot * 0.19, foot * 0.04),
        ]);
        let mut foot_and_leg = through(&ovals, CORNERS, skin, [false, true]);
        let mut claws = Vec::new();
        for (turn, long, back) in self.toes {
            let way = Quat::from_rotation_y(turn.to_radians()) * self.ahead;
            let from = self.on(0.3 - back, 0.055) + way * foot * 0.04;
            let toe = |share: f32, up: f32, thick: f32| {
                let at = from.with_y(up * foot) + way * long * foot * share;
                Oval::new(at, way, Vec3::Y, thick * foot, thick * foot * 0.9)
            };
            let bones = [
                toe(0.1, 0.06, 0.055),
                toe(0.55, 0.07, 0.048),
                toe(1.0, 0.04, 0.034),
            ];
            foot_and_leg.add_shaped(through(&bones, 5, None, [false, true]));
            let end = bones[2];
            spike(&mut claws, &end, way * foot * 0.13 - Vec3::Y * foot * 0.034);
        }
        (foot_and_leg, claws)
    }

    /// A tortoise's, and its nails.
    fn stump(&self, skin: Option<&Skin>) -> (Shaped, Vec<Triangle>) {
        let thin = self.thin.max(self.foot * 0.42);
        let mut ovals = self.shank(1.05);
        let sole = |up: f32, thick: f32| {
            let at = self.ground.with_y(up);
            Oval::new(
                at + Vec3::Z * thin * 0.1,
                Vec3::NEG_Y,
                Vec3::Z,
                thin * thick,
                thin * thick,
            )
        };
        ovals.extend([
            sole(thin * 0.5, 1.02),
            sole(thin * 0.14, 1.12),
            sole(1.0, 1.02),
        ]);
        let foot_and_leg = through(&ovals, CORNERS, skin, [false, true]);
        let mut nails = Vec::new();
        for turn in [-54.0_f32, -20.0, 14.0, 48.0] {
            let way = Quat::from_rotation_y(turn.to_radians()) * self.ahead;
            let at = self.ground + way * thin * 1.02 + Vec3::Y * thin * 0.24;
            let root = Oval::new(at, way, Vec3::Y, thin * 0.2, thin * 0.16);
            spike(&mut nails, &root, way * thin * 0.38 - Vec3::Y * thin * 0.2);
        }
        (foot_and_leg, nails)
    }

    fn drawn(&self, kind: &Kind, skin: Option<&Skin>) -> (Shaped, Vec<Triangle>) {
        match kind.is {
            Is::Tortoise => self.stump(skin),
            _ => self.clawed(skin),
        }
    }
}

/// A point on from the end of an oval, three-sided.
fn spike(triangles: &mut Vec<Triangle>, root: &Oval, to: Vec3) {
    let tip = root.at + to;
    let round = [0.25, 0.58, 0.92].map(|turn| root.point(turn) - root.along * root.up * 0.3);
    for at in 0..3 {
        triangles.push([round[at], round[(at + 1) % 3], tip.with_y(tip.y.max(1.0))]);
    }
}

fn legs(layout: &Layout) -> impl Iterator<Item = Leg> {
    (layout.limbs())
        .filter(|limb| limb.side == Side::Left && is_leg(limb))
        .map(|limb| Leg::of(layout, limb))
}

/// Its legs from the skin down, with their feet.
pub(super) fn build(body: &mut Shaped, layout: &Layout, skin: &Skin) {
    let kind = Kind::of(layout);
    for leg in legs(layout) {
        body.add_both(leg.drawn(&kind, Some(skin)).0);
    }
}

/// The claws of every foot.
pub(super) fn claws(layout: &Layout) -> Vec<Triangle> {
    let kind = Kind::of(layout);
    on_both(
        legs(layout)
            .flat_map(|leg| leg.drawn(&kind, None).1)
            .collect(),
    )
}
