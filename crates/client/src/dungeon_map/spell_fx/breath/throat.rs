//! The glow in a throat drawing breath: along the neck, brightening from
//! nothing until it leaves by the mouth. Kept by the model's own joints, so it
//! goes with the neck, and lighting what is round it.

use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::id::Id;

use super::super::super::fixed_lights::MovingGlows;
use super::super::kit::glow_material;
use super::looks;
use super::sprite::{Pictures, Sprite3d};
use crate::common::rig::JointRole;
use crate::common::{Breathing, Other, Rig};
use crate::dungeon_map::parts::ScenePiece;
use crate::view3d::{ModelAnchor, ModelJoint, TokenView, ViewCamera};

/// Glows along the neck, and how big each is of its neck's length.
const ALONG: usize = 5;
const THICK: f32 = 0.65;

/// Drawn after the model it is in, though its middle is no nearer: far enough
/// in front, in world units, when sorted.
const IN_FRONT: f32 = 40.0;

/// How long the last of it takes to leave by the mouth, in seconds: as long as
/// puffs do (`out::BLOWS`), which leave from where it is.
const LEAVES: f32 = 0.9;

/// One light of the glow in `owner`'s throat, `along` from the body to the
/// mouth, `size` across at its fullest.
#[derive(Component)]
pub(crate) struct ThroatGlow {
    owner: Entity,
    along: f32,
    /// The joint it is at, where from it and how big, in the model's
    /// millimetres.
    joint: Entity,
    at: Vec3,
    size: f32,
}

/// How bright the glow is `along` the throat (0 the body, 1 the mouth) with
/// the breath `drawn` this far: rising from the body as it is drawn.
fn brightness(drawn: f32, along: f32) -> f32 {
    let reached = (drawn * 1.6 - along * 0.6).clamp(0.0, 1.0);
    reached * (0.35 + 0.65 * drawn)
}

/// Where each light goes: the joint it hangs from, its place there and its
/// size, in the model's millimetres, from the body to the mouth.
fn places(rig: &Rig, mouth: u8) -> Vec<(usize, Vec3, f32)> {
    let nth = |role: JointRole| {
        let of_role = rig.joints.iter().enumerate();
        of_role
            .filter(move |(_, joint)| joint.role == role)
            .nth(usize::from(mouth))
    };
    let Some((head, skull)) = nth(JointRole::Head) else {
        return Vec::new();
    };
    let (neck, throat) = nth(JointRole::Neck).unwrap_or((head, skull));
    let bone = throat.to - throat.from;
    let mut places: Vec<(usize, Vec3, f32)> = (0..ALONG)
        .map(|n| {
            let share = (n as f32 + 0.5) / ALONG as f32;
            // A neck narrows towards the head.
            let size = bone.length() * THICK * (1.15 - 0.35 * share);
            (neck, bone * share, size)
        })
        .collect();
    // And at the mouth.
    let jaw = skull.to - skull.from;
    places.push((head, jaw * 0.85, jaw.length() * 0.45));
    places
}

/// Brightens each throat as its breath is drawn, and puts it out after.
#[allow(clippy::type_complexity, reason = "a Bevy system's queries")]
pub(crate) fn glow_throats(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut lights: ResMut<MovingGlows>,
    breathing: Query<&Breathing>,
    joints: Query<&GlobalTransform, With<ModelJoint>>,
    mut glows: Query<(
        Entity,
        &ThroatGlow,
        &mut Sprite3d,
        &mut Transform,
        &MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let now = time.elapsed_secs();
    for (entity, glow, mut sprite, mut transform, material) in &mut glows {
        let breath = breathing.get(glow.owner).ok();
        let bright = breath.map_or(0.0, |breath| match (breath.out, breath.ended) {
            (Some(at), _) | (None, Some(at)) => {
                let left = 1.0 - (now - at) / LEAVES;
                left.max(0.0) * brightness(1.0, glow.along)
            }
            (None, None) => brightness(breath.drawn(now), glow.along),
        });
        let shows = bright > 0.0 || breath.is_some_and(Breathing::drawing);
        let (Some(breath), Ok(joint), true) = (breath, joints.get(glow.joint), shows) else {
            commands.entity(entity).try_despawn();
            continue;
        };
        let looks = looks(breath.kind);
        sprite.at = joint.transform_point(glow.at);
        transform.scale = joint.scale() * glow.size * (0.7 + 0.3 * bright);
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.base_color = Color::LinearRgba(looks.glow * bright * 0.6);
        }
        // One light for the whole throat, at the mouth.
        if glow.along >= 1.0 {
            lights
                .0
                .push((sprite.at.xz(), looks.light.to_vec3() * bright));
        }
    }
}

/// Hangs lights in the throat of everyone who begins to draw breath.
pub(crate) fn hang_glows(
    mut commands: Commands,
    pictures: Res<Pictures>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    breathing: Query<&Breathing>,
    views: Query<&TokenView>,
    anchors: Query<(&ModelAnchor, &ChildOf)>,
    glows: Query<&ThroatGlow>,
) {
    for (anchor, child_of) in &anchors {
        let Some((owner, breath)) = (views.get(child_of.parent()).ok())
            .and_then(|view| Some((view.owner, breathing.get(view.owner).ok()?)))
        else {
            continue;
        };
        if !breath.drawing() || glows.iter().any(|glow| glow.owner == owner) {
            continue;
        }
        let Some(model) = anchor.model() else {
            continue;
        };
        let places = places(&model.0.rig, breath.mouth);
        let last = places.len().saturating_sub(1).max(1) as f32;
        for (n, (joint, at, size)) in places.into_iter().enumerate() {
            let Some(&joint) = anchor.joints().get(joint) else {
                continue;
            };
            let mut material = glow_material(LinearRgba::BLACK);
            material.depth_bias = IN_FRONT;
            material.base_color_texture = Some(pictures.glow.clone());
            commands.spawn((
                ThroatGlow {
                    owner,
                    along: n as f32 / last,
                    joint,
                    at,
                    size,
                },
                Sprite3d {
                    at: Vec3::ZERO,
                    turn: 0.0,
                    nearer: 0.5,
                },
                Mesh3d(pictures.square.clone()),
                MeshMaterial3d(materials.add(material)),
                Transform::from_scale(Vec3::ZERO),
                NotShadowCaster,
                ScenePiece,
            ));
        }
    }
}

/// Puts each light where its joint is drawn this frame, not where it was the
/// last: a neck thrust out would leave its glow behind.
#[allow(clippy::type_complexity, reason = "a Bevy system's queries")]
pub(crate) fn keep_to_necks(
    camera: Single<&GlobalTransform, (With<ViewCamera>, Without<ThroatGlow>)>,
    joints: Query<&GlobalTransform, (With<ModelJoint>, Without<ThroatGlow>)>,
    mut glows: Query<(
        &ThroatGlow,
        &mut Sprite3d,
        &mut Transform,
        &mut GlobalTransform,
    )>,
) {
    for (glow, mut sprite, mut transform, mut place) in &mut glows {
        if let Ok(joint) = joints.get(glow.joint) {
            sprite.at = joint.transform_point(glow.at);
            sprite.face(camera.rotation(), &mut transform);
            *place = GlobalTransform::from(*transform);
        }
    }
}

/// Where the mouths of those breathing are drawn, by their throats' glow.
#[derive(SystemParam)]
pub(crate) struct ThroatMouths<'w, 's> {
    owners: Query<'w, 's, &'static Other>,
    glows: Query<'w, 's, (&'static ThroatGlow, &'static Sprite3d)>,
}

impl ThroatMouths<'_, '_> {
    /// The mouth of `who`, in the world, if its throat still glows.
    pub(super) fn of(&self, who: Id) -> Option<Vec3> {
        let mouths = self.glows.iter().filter(|(glow, _)| glow.along >= 1.0);
        mouths
            .into_iter()
            .find(|(glow, _)| self.owners.get(glow.owner).is_ok_and(|one| one.id == who))
            .map(|(_, sprite)| sprite.at)
    }
}

#[cfg(test)]
mod tests;
