//! The outline worn things are made to fit: the ovals of a people's trunk, straight from
//! one to the next, with the round neck, shoulders, arms and legs. Their skin is kept
//! inside it, so none shows through what is worn, some of it 1.5 mm off.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::{features, point, trunk};
use super::beast_head::beast_shape;
use super::person::upper;
use super::rump::{TailRoot, person_tail};
use super::solid::ball;
use super::torso::Torso;

/// A round length between two points, its ends flat, with its radius at each.
#[derive(Clone, Copy, Debug)]
struct Cone {
    from: (Vec3, f32),
    to: (Vec3, f32),
}

impl Cone {
    fn outside(&self, at: Vec3) -> f32 {
        let way = self.to.0 - self.from.0;
        let long = way.length().max(1.0);
        let along = way / long;
        let up = (at - self.from.0).dot(along);
        let share = (up / long).clamp(0.0, 1.0);
        let radius = self.from.1 + (self.to.1 - self.from.1) * share;
        let round = (at - self.from.0 - along * up).length() - radius;
        round.max(up - long).max(-up)
    }
}

/// The room there is for the head of a people that isn't a person's: a helmet's bowl
/// above the brow and behind, and all there is in front of the face, as the head's own
/// rings are kept (`shared::body::MeasuredHead::on_frame`).
#[derive(Clone, Copy, Debug)]
struct HeadRoom {
    middle: Vec3,
    half: Vec3,
    /// The lowest a jaw goes, the height of the brow and where the face begins.
    low: f32,
    brow: f32,
    face: f32,
}

impl HeadRoom {
    fn of(layout: &Layout) -> Self {
        let (across, deep) = layout.head.half;
        let half = Vec3::new(across as f32, layout.head.length as f32 / 2.0, deep as f32);
        let middle = features::skull(layout);
        HeadRoom {
            middle,
            half,
            low: middle.y - half.y * 1.15,
            brow: middle.y + half.y * 0.17,
            face: middle.z + half.z * 0.3,
        }
    }

    fn outside(&self, at: Vec3) -> f32 {
        let bowl = ball(at - self.middle, self.half);
        let muzzle = (at.y - self.brow).max(self.face - at.z);
        bowl.min(muzzle).max(self.low - at.y)
    }
}

#[derive(Clone, Debug)]
pub(super) struct Outline {
    torso: Torso,
    cones: Vec<Cone>,
    /// The round of the shoulder: its middle and radius.
    shoulder: Option<(Vec3, f32)>,
    head: Option<HeadRoom>,
    tail: Option<TailRoot>,
}

impl Outline {
    pub(super) fn of(layout: &Layout) -> Self {
        let (root, chin) = (trunk::neck_root(layout), point(layout.chin()));
        let up = (chin - root).normalize_or(Vec3::Y);
        let neck = layout.neck.radius as f32;
        let mut cones = vec![Cone {
            from: (root - up * 20.0, neck),
            // On into the head, which hides its end.
            to: (chin + up * neck * 2.0, neck),
        }];
        let head = beast_shape(layout).map(|_| HeadRoom::of(layout));
        if let Some(head) = &head {
            // Widening into the skull, as a person's does.
            cones.push(Cone {
                from: (root.lerp(chin, 0.4), neck),
                to: (head.middle, head.half.x.max(neck)),
            });
        }
        let mut shoulder = None;
        if let Some((from, to, arm)) = upper(layout, true)
            && let [Some(above), Some(below), ..] = arm.bones
        {
            let thick = above.radius as f32;
            cones.push(Cone {
                from: (from, thick),
                to: (to, below.radius as f32 * 1.05),
            });
            shoulder = Some((from, thick * 1.15));
        }
        if let Some((from, to, leg)) = upper(layout, false)
            && let Some(bone) = leg.bones[0]
        {
            cones.push(Cone {
                from: (from, bone.radius as f32),
                to: (to, bone.end_radius as f32),
            });
        }
        Outline {
            torso: Torso::plain(layout),
            cones,
            shoulder,
            head,
            tail: person_tail(layout),
        }
    }

    /// How far a point of the body's left half is outside it, about.
    pub(super) fn outside(&self, at: Vec3) -> f32 {
        let cones = self.cones.iter().map(|cone| cone.outside(at));
        let shoulder =
            (self.shoulder).map_or(f32::MAX, |(middle, round)| at.distance(middle) - round);
        let head = self.head.map_or(f32::MAX, |head| head.outside(at));
        let tail = self.tail.as_ref().map_or(f32::MAX, |tail| tail.outside(at));
        cones.fold(
            self.torso.outside(at).min(shoulder).min(head).min(tail),
            f32::min,
        )
    }
}
