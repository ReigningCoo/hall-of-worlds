//! Bodies collapsing (combat feedback plan PR 6): a model lying down that
//! fell (`common::Lying::fell`, a creature seen to die) is posed in its
//! collapse (`action::collapse_pose`) each frame, and then lies limp in it, posed
//! no more (`LiesStill`).
//! `apply::animate` leaves every lying model alone; one that never fell
//! (a body first seen lying) keeps its rest pose. A snake turns over onto its back in
//! the bends it lies in (`gait::lie`), seen to die or not; a wyrm comes down on its
//! side (`wyrm`); an insect, a spider or a scorpion rolls onto its back, its legs drawn
//! in (`belly_up`); a drider or a scorpion man drops onto its belly (`sunk`).

use std::f32::consts::PI;

use bevy::prelude::*;

use self::belly_up::belly_up;
use self::sunk::sunk;
use super::action::collapse_pose;
use super::folded::hold;
use super::gait::{Body, lie};
use super::pose::Pose;
use super::stride::Walker;
use super::wyrm;
use crate::common::Lying;
use crate::view3d::{ModelAnchor, ModelJoint, TokenView};

mod belly_up;
mod pointed;
mod sunk;

/// The models' joints, apart from the anchors and token views.
type Joints<'w, 's> = Query<
    'w,
    's,
    (&'static ModelJoint, &'static mut Transform),
    (Without<ModelAnchor>, Without<TokenView>),
>;

/// On a body's anchor once it has been posed at the end of its collapse: the
/// root joint of the model posed, as a model changed has new joints.
#[derive(Component)]
pub(super) struct LiesStill(Entity);

/// Whether a body `fallen` this far through its collapse is posed for good
/// already, its model's root joint being `root`.
fn lies_still(still: Option<&LiesStill>, root: Option<Entity>, fallen: f32) -> bool {
    fallen >= 1.0 && still.is_some_and(|still| Some(still.0) == root)
}

/// Every model's anchor, with its walk and whether it lies still.
type Anchors<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ModelAnchor,
        &'static ChildOf,
        Option<&'static Walker>,
        Option<&'static LiesStill>,
    ),
>;

/// Poses every fallen body's model in its collapse, until it lies still.
pub(super) fn collapse(
    mut commands: Commands,
    time: Res<Time>,
    views: Query<&TokenView>,
    lying: Query<&Lying>,
    anchors: Anchors,
    mut joints: Joints,
) {
    let now = time.elapsed_secs();
    for (entity, anchor, child_of, walker, still) in &anchors {
        let Some(model) = anchor.model() else {
            continue;
        };
        let Ok(view) = views.get(child_of.parent()) else {
            continue;
        };
        let Ok(lies) = lying.get(view.owner) else {
            // Up again (a companion): `animate` moves it from now on.
            if still.is_some() {
                commands.entity(entity).remove::<LiesStill>();
            }
            continue;
        };
        let rig = &model.0.rig;
        if lies.fell.is_none() && !rig.lies_flat() {
            continue;
        }
        let (root, fallen) = (anchor.joints().first().copied(), lies.fallen(now));
        if lies_still(still, root, fallen) {
            continue;
        }
        let body = Body::of(rig);
        let count = rig.joints.len();
        let mut pose = Pose::rest(count);
        let wyrm = wyrm::Bones::of(rig);
        let standing = Walker::new(0.0);
        if let Some(bones) = &wyrm {
            wyrm::dying(&mut pose, bones, walker.unwrap_or(&standing), fallen);
        } else if rig.slither && rig.lies_flat() {
            let over = PI * fallen * fallen * (3.0 - 2.0 * fallen);
            lie(&mut pose, &body, walker.unwrap_or(&standing), over);
        }
        if let Some(back) = rig.on_its_back {
            belly_up(&mut pose, rig, back, fallen);
        } else if let Some(belly) = rig.on_its_belly {
            sunk(&mut pose, rig, belly, fallen);
        } else if !rig.jelly && wyrm.is_none() {
            collapse_pose(&body, count, fallen).over(&mut pose, rig, 1.0);
            hold(&mut pose, rig);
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
                    transform.scale = sagged(fallen);
                }
            }
            transform.translation = place;
            transform.rotation = turn;
        }
        if fallen >= 1.0
            && let Some(root) = root
        {
            commands.entity(entity).insert(LiesStill(root));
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
