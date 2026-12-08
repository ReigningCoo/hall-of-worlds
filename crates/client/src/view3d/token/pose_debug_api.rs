//! `client.pose`: bends a named joint of every model in sight (or puts them all back
//! at rest), for checking skinning by screenshot. See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};

use super::model::ModelJoint;
use super::{ModelAnchor, TokenView};
use crate::player::Player;

pub(in crate::view3d) fn add(app: &mut App) {
    app.add_debug_method("client.pose", pose);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    /// The joint's name (`common::RigJoint::name`: `arm.left.1` the elbow,
    /// `leg.right.1` the knee, `neck`); none with `rest` to put every joint back.
    joint: Option<String>,
    /// How far to turn it, in degrees (positive by the right-hand rule).
    #[serde(default)]
    degrees: f32,
    /// What to turn it about, in the model's space: `x` across (bending forwards
    /// is negative for a limb hanging down), `y` up, `z` forwards. `x` if not given.
    axis: Option<char>,
    /// Only the player's own model.
    #[serde(default)]
    player: bool,
    /// Every joint of the models back at rest first.
    #[serde(default)]
    rest: bool,
}

/// `client.pose {joint?, degrees?, axis?, player?, rest?}`: turns that joint of
/// every model (or the player's) from its rest place by the angle; answers how many
/// were posed, or the joint names of the first model when none has that joint.
fn pose(
    In(request): In<Option<Value>>,
    views: Query<&TokenView>,
    players: Query<(), With<Player>>,
    anchors: Query<&ModelAnchor>,
    mut joints: Query<(&ModelJoint, &mut Transform)>,
) -> BrpResult {
    let asked: Params = params(request)?;
    let axis = match asked.axis.unwrap_or('x') {
        'x' => Vec3::X,
        'y' => Vec3::Y,
        'z' => Vec3::Z,
        other => return Err(refused(format!("axis {other} is not x, y or z"))),
    };
    let turn = Quat::from_axis_angle(axis, asked.degrees.to_radians());
    let mut posed = 0;
    let mut names: Option<Vec<String>> = None;
    for view in &views {
        if asked.player && players.get(view.owner).is_err() {
            continue;
        }
        let Ok(anchor) = anchors.get(view.model) else {
            continue;
        };
        let Some(model) = anchor.model() else {
            continue;
        };
        let rig = &model.0.rig;
        if asked.rest {
            for &entity in anchor.joints() {
                if let Ok((joint, mut transform)) = joints.get_mut(entity) {
                    *transform = Transform::from_translation(rig.rest_local(joint.0));
                }
            }
        }
        let Some(name) = &asked.joint else {
            posed += 1;
            continue;
        };
        let Some(at) = rig.named(name) else {
            names.get_or_insert_with(|| rig.joints.iter().map(|joint| joint.name()).collect());
            continue;
        };
        if let Some(&entity) = anchor.joints().get(at)
            && let Ok((_, mut transform)) = joints.get_mut(entity)
        {
            transform.rotation = turn;
            posed += 1;
        }
    }
    if posed == 0
        && let Some(names) = names
    {
        return Err(refused(format!(
            "no model has that joint; one has {names:?}"
        )));
    }
    Ok(json!({ "posed": posed }))
}
