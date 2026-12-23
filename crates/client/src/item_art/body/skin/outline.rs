//! The outline worn things are made to fit: the ovals of a people's trunk, straight from
//! one to the next, with the round neck, shoulders, arms and legs. Their skin is kept
//! inside it, so none shows through what is worn, some of it 1.5 mm off.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::{point, trunk};
use super::person::upper;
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

#[derive(Clone, Debug)]
pub(super) struct Outline {
    torso: Torso,
    cones: Vec<Cone>,
    /// The round of the shoulder: its middle and radius.
    shoulder: Option<(Vec3, f32)>,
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
        }
    }

    /// How far a point of the body's left half is outside it, about.
    pub(super) fn outside(&self, at: Vec3) -> f32 {
        let cones = self.cones.iter().map(|cone| cone.outside(at));
        let shoulder =
            (self.shoulder).map_or(f32::MAX, |(middle, round)| at.distance(middle) - round);
        cones.fold(self.torso.outside(at).min(shoulder), f32::min)
    }
}
