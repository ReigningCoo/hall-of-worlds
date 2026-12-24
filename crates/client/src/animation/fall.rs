//! Bodies collapsing (combat feedback plan PR 6): a model lying down that
//! fell (`common::Lying::fell`, a creature seen to die) is posed in its
//! collapse (`action::collapse_pose`) each frame, and then lies limp in it.
//! `apply::animate` leaves every lying model alone; one that never fell
//! (a body first seen lying) keeps its rest pose. A snake turns over onto its back in
//! the bends it lies in (`gait::lie`), seen to die or not; an insect, a spider
//! or a scorpion rolls onto its back, its legs drawn in (`belly_up`).

use std::f32::consts::PI;

use bevy::prelude::*;

use self::belly_up::belly_up;
use super::action::collapse_pose;
use super::gait::{Body, lie};
use super::pose::Pose;
use super::stride::Walker;
use crate::common::Lying;
use crate::view3d::{ModelAnchor, ModelJoint, TokenView};

mod belly_up;

/// The models' joints, apart from the anchors and token views.
type Joints<'w, 's> = Query<
    'w,
    's,
    (&'static ModelJoint, &'static mut Transform),
    (Without<ModelAnchor>, Without<TokenView>),
>;

/// Poses every fallen body's model in its collapse.
pub(super) fn collapse(
    time: Res<Time>,
    views: Query<&TokenView>,
    lying: Query<&Lying>,
    anchors: Query<(&ModelAnchor, &ChildOf, Option<&Walker>)>,
    mut joints: Joints,
) {
    let now = time.elapsed_secs();
    for (anchor, child_of, walker) in &anchors {
        let Some(model) = anchor.model() else {
            continue;
        };
        let Ok(view) = views.get(child_of.parent()) else {
            continue;
        };
        let Ok(lies) = lying.get(view.owner) else {
            continue;
        };
        let rig = &model.0.rig;
        if lies.fell.is_none() && !rig.lies_flat() {
            continue;
        }
        let body = Body::of(rig);
        let count = rig.joints.len();
        let mut pose = Pose::rest(count);
        if rig.slither && rig.lies_flat() {
            let fallen = lies.fallen(now);
            let over = PI * fallen * fallen * (3.0 - 2.0 * fallen);
            let still = Walker::new(0.0);
            lie(&mut pose, &body, walker.unwrap_or(&still), over);
        }
        if let Some(back) = rig.on_its_back {
            belly_up(&mut pose, rig, back, lies.fallen(now));
        } else if !rig.jelly {
            collapse_pose(&body, count, lies.fallen(now)).over(&mut pose, rig, 1.0);
        }
        for &joint in anchor.joints() {
            let Ok((ModelJoint(at), mut transform)) = joints.get_mut(joint) else {
                continue;
            };
            let Some(&turn) = pose.turns.get(*at) else {
                continue;
            };
            let mut place = rig.rest_local(*at);
            if rig.joints[*at].parent.is_none() {
                place += pose.lift;
                if rig.jelly {
                    transform.scale = sagged(lies.fallen(now));
                }
            }
            transform.translation = place;
            transform.rotation = turn;
        }
    }
}

/// The scale of an ooze's or a slime's root joint by how far through its collapse it is:
/// it sinks into a low heap, spreading as it does.
fn sagged(fallen: f32) -> Vec3 {
    let gone = fallen * fallen * (3.0 - 2.0 * fallen);
    let wide = 1.0 + 0.2 * gone;
    Vec3::new(wide, 1.0 - 0.6 * gone, wide)
}

#[cfg(test)]
mod tests;
