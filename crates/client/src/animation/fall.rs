//! Bodies collapsing (combat feedback plan PR 6): a model lying down that
//! fell (`common::Lying::fell`, a creature seen to die) is posed in its
//! collapse (`action::collapse_pose`) each frame, and then lies limp in it.
//! `apply::animate` leaves every lying model alone; one that never fell
//! (a body first seen lying) keeps its rest pose.

use bevy::prelude::*;

use super::action::collapse_pose;
use super::gait::Body;
use super::pose::Pose;
use crate::common::Lying;
use crate::view3d::{ModelAnchor, ModelJoint, TokenView};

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
    anchors: Query<(&ModelAnchor, &ChildOf)>,
    mut joints: Joints,
) {
    let now = time.elapsed_secs();
    for (anchor, child_of) in &anchors {
        let Some(model) = anchor.model() else {
            continue;
        };
        let Ok(view) = views.get(child_of.parent()) else {
            continue;
        };
        let Ok(lies) = lying.get(view.owner) else {
            continue;
        };
        if lies.fell.is_none() {
            continue;
        }
        let rig = &model.0.rig;
        let body = Body::of(rig);
        let count = rig.joints.len();
        let mut pose = Pose::rest(count);
        collapse_pose(&body, count, lies.fallen(now)).over(&mut pose, rig, 1.0);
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
            }
            transform.translation = place;
            transform.rotation = turn;
        }
    }
}
