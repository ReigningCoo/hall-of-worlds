//! The shapes a wyrm's body takes: every bone's heading and rise over the ground, and
//! where its forebody is. Angles in radians, lengths in millimetres.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::super::pose::Pose;
use super::super::stride::Walker;
use super::bones::Bones;

/// How far it bends from its way at the widest, going and lying drawn up.
const GOING: f32 = 1.0;
const LYING: f32 = 1.72;
/// How many waves lie along it at once, and how far back the first has come to its widest.
const WAVES: f32 = 1.35;
const WIDEST: f32 = 0.28;
/// How much shorter than straight it is as it goes.
const DRAWN_IN: f32 = 0.765;

/// How far up the first bones go from the forebody back when it rears, and as it strikes
/// down; the neck and the head after them.
const REARED: [f32; 6] = [0.55, 1.2, 1.5, 1.25, 0.75, 0.3];
const REARED_NECK: [f32; 2] = [0.2, -0.22];
const STRUCK: [f32; 6] = [-0.35, 0.45, 1.05, 1.1, 0.7, 0.28];
const STRUCK_NECK: [f32; 2] = [-0.55, -0.35];
/// How far back it draws its head before a strike.
const WOUND_BACK: f32 = 0.3;

/// Which way a bone goes: round from straight ahead, to its left, and up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Way {
    pub yaw: f32,
    pub up: f32,
}

impl Way {
    pub(super) fn turn(self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.up)
    }

    fn mixed(self, other: Way, share: f32) -> Way {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        Way {
            yaw: mix(self.yaw, other.yaw),
            up: mix(self.up, other.up),
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Shape {
    /// Each of the row's, front to back.
    pub row: Vec<Way>,
    /// The neck's, up from level, and the head's, up from how it is held at rest.
    pub neck: Way,
    pub head: Way,
    /// The forebody's back end.
    pub root: Vec3,
}

/// How far one goes while a wave passes down it.
pub(in crate::animation) fn wave_length(bones: &Bones) -> f32 {
    bones.long() * DRAWN_IN / WAVES
}

/// In its bends on the ground, going or drawn up as it lies.
pub(super) fn lying(bones: &Bones, walker: &Walker) -> Shape {
    let count = (bones.row.len() - 1) as f32;
    let bend = LYING + (GOING - LYING) * super::smooth(walker.wyrm.going);
    // No two lie alike.
    let phase = walker.phase + walker.seed / TAU;
    let row = (0..bones.row.len()).map(|at| {
        let along = at as f32 / count;
        let grows = (along / WIDEST).min(1.0);
        Way {
            yaw: bend * grows * (2.0 - grows) * (TAU * (phase - WAVES * along)).sin(),
            up: 0.0,
        }
    });
    let mut shape = Shape {
        row: row.collect(),
        neck: Way {
            yaw: 0.0,
            up: bones.neck_rises,
        },
        head: Way::default(),
        root: bones.root,
    };
    // Its middle over its place.
    let ends = shape.ends(bones);
    let middle = ends.iter().sum::<Vec3>() / ends.len() as f32;
    shape.root -= middle.with_y(0.0);
    shape
}

/// Its forebody reared up from how it lies, its hind part where it was.
pub(super) fn reared(bones: &Bones, lies: &Shape) -> Shape {
    raised(bones, lies, REARED, REARED_NECK)
}

/// Striking down from there: drawn back (`stroke` 0) to struck (1).
pub(super) fn struck(bones: &Bones, lies: &Shape, stroke: f32) -> Shape {
    let [neck, head] = REARED_NECK;
    let back = raised(
        bones,
        lies,
        REARED.map(|up| up + WOUND_BACK * up.min(1.0)),
        [neck + WOUND_BACK, head - WOUND_BACK],
    );
    back.mixed(&raised(bones, lies, STRUCK, STRUCK_NECK), stroke)
}

fn raised(bones: &Bones, lies: &Shape, up: [f32; 6], [neck, head]: [f32; 2]) -> Shape {
    let mut shape = lies.clone();
    for (at, way) in shape.row.iter_mut().enumerate() {
        way.up = up.get(at).copied().unwrap_or(0.0);
        // Straight ahead in front, easing into its bends.
        way.yaw *= ((at as f32 - 2.0) / 6.0).clamp(0.0, 1.0);
    }
    shape.neck = Way { yaw: 0.0, up: neck };
    shape.head = Way { yaw: 0.0, up: head };
    // From where the first bone on the ground already is.
    let foot = up.len();
    let gone = lies.ends(bones)[foot] - shape.ends(bones)[foot];
    shape.root += gone;
    shape
}

impl Shape {
    /// The middle line's points: the front of the forebody, then every bone's back end.
    pub(super) fn ends(&self, bones: &Bones) -> Vec<Vec3> {
        let ahead = |at: usize| self.row[at].turn() * Vec3::Z * bones.row[at].long;
        let mut on = self.root;
        let mut ends = vec![on + ahead(0), on];
        for at in 1..self.row.len() {
            on -= ahead(at);
            ends.push(on);
        }
        ends
    }

    /// This one, `share` of the way to `other`.
    pub(super) fn mixed(&self, other: &Shape, share: f32) -> Shape {
        Shape {
            row: (self.row.iter().zip(&other.row))
                .map(|(from, to)| from.mixed(*to, share))
                .collect(),
            neck: self.neck.mixed(other.neck, share),
            head: self.head.mixed(other.head, share),
            root: self.root.lerp(other.root, share),
        }
    }

    /// Its neck and head let down onto the ground by `share`.
    pub(super) fn limp(&self, bones: &Bones, share: f32) -> Shape {
        let mut shape = self.clone();
        let drop = (bones.root.y * 0.45 / bones.neck.long).min(1.0).asin();
        shape.neck = self.neck.mixed(
            Way {
                yaw: 0.35,
                up: -drop,
            },
            share,
        );
        shape.head = self.head.mixed(Way { yaw: 0.6, up: 0.0 }, share);
        shape
    }

    /// Lays it in `pose`, every bone rolled `over` about its own length.
    pub(super) fn onto(&self, pose: &mut Pose, bones: &Bones, over: f32) {
        let rolled = Quat::from_rotation_z(over);
        let whole = |way: Way| way.turn() * rolled;
        let root = whole(self.row[0]);
        let mut before = Quat::IDENTITY;
        for (bone, way) in bones.row.iter().zip(&self.row) {
            let now = whole(*way);
            pose.turns[bone.joint] = (before.inverse() * now).normalize();
            before = now;
        }
        // Brought down level first, to roll about its own length.
        let neck = whole(self.neck) * Quat::from_rotation_x(bones.neck_rises);
        pose.turns[bones.neck.joint] = (root.inverse() * neck).normalize();
        pose.turns[bones.head.joint] = (neck.inverse() * whole(self.head)).normalize();
        pose.lift = self.root - bones.root;
    }
}
