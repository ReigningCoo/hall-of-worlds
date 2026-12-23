//! Creatures' 3D models (`common::TokenModel`), standing on their tokens' bases in
//! place of their icons, with a black outline and their x-ray.

use bevy::light::NotShadowCaster;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;

use super::{HullMaterials, TokenView};
use crate::common::{CasterMaterial, ModelMaterial, Rig, Token, TokenGlow, TokenModel};

/// One of a token's model's joints: its index in the rig (`Rig::joints`).
#[derive(Component, Clone, Copy, Debug)]
pub struct ModelJoint(pub usize);

/// A token's own joints for a rig, at rest, each under its parent (the root under
/// the anchor), in the rig's order.
fn spawn_joints(commands: &mut Commands, anchor: Entity, rig: &Rig) -> Vec<Entity> {
    let mut joints: Vec<Entity> = Vec::with_capacity(rig.joints.len());
    for (at, joint) in rig.joints.iter().enumerate() {
        let parent = joint.parent.map_or(anchor, |up| joints[up]);
        let spawned = commands
            .spawn((
                ModelJoint(at),
                Transform::from_translation(rig.rest_local(at)),
                Visibility::Inherited,
                ChildOf(parent),
            ))
            .id();
        joints.push(spawned);
    }
    joints
}

/// World units a millimetre of a model is drawn: a person of the usual height stands
/// about as tall as the pictures did, on a base drawn to the same scale.
pub const MODEL_SCALE: f32 = 0.0124;

/// The point on top of a token's base a model stands on, turned about the
/// vertical the way its owner faces (`turn_models`), scaled from millimetres.
/// `shown` is the model and attitude colour it has; `angle` how far it is
/// turned now, in radians.
#[derive(Component, Default)]
pub struct ModelAnchor {
    pub(super) shown: Option<(TokenModel, usize, Option<TokenGlow>)>,
    pub(super) angle: Option<f32>,
    /// The model's joints on this token, by the index of its rig's (`Rig::joints`),
    /// each a child of its parent joint, the root a child of the anchor.
    pub(super) joints: Vec<Entity>,
}

impl ModelAnchor {
    /// The model shown, if any.
    pub fn model(&self) -> Option<&TokenModel> {
        self.shown.as_ref().map(|(model, ..)| model)
    }

    /// The joint entities of the model shown, in its rig's order: turn one's
    /// `Transform` to pose the model (its rest place is `Rig::rest_local`).
    pub fn joints(&self) -> &[Entity] {
        &self.joints
    }
}

/// One of a model's pieces, with the material it usually has (`flash` makes it red).
#[derive(Component)]
pub struct ModelPart(pub(super) Handle<ModelMaterial>);

/// Shows each token owner's `TokenModel` on its anchor, rebuilding it when the model or
/// how its owner feels changes, and taking it away when there is none.
pub fn sync_models(
    mut commands: Commands,
    (mut hulls, caster): (ResMut<HullMaterials>, Res<CasterMaterial>),
    mut hull_materials: ResMut<Assets<super::hull::HullMaterial>>,
    owners: Query<(&Token, Option<&TokenModel>, Option<&TokenGlow>)>,
    views: Query<&TokenView>,
    mut anchors: Query<(Entity, &mut ModelAnchor, &ChildOf)>,
    mut visibility: Query<&mut Visibility, Without<ModelAnchor>>,
) {
    for (anchor, mut shown, child_of) in &mut anchors {
        let Ok(view) = views.get(child_of.parent()) else {
            continue;
        };
        let wanted = owners
            .get(view.owner)
            .ok()
            .and_then(|(token, model, glow)| {
                model.map(|model| (model.clone(), token.attitude as usize, glow.copied()))
            });
        if shown.shown == wanted {
            continue;
        }
        commands.entity(anchor).despawn_children();
        shown.shown = wanted.clone();
        shown.joints.clear();
        // The model stands over its base and would count as hiding it, so the base's
        // x-ray only shows without one; the model's own shows where it is.
        let no_base = owners
            .get(view.owner)
            .is_ok_and(|(token, ..)| token.no_base);
        let base_xray = match no_base || wanted.is_some() {
            true => Visibility::Hidden,
            false => Visibility::Inherited,
        };
        for part in [view.xray_body, view.xray_outline] {
            if let Ok(mut shown) = visibility.get_mut(part) {
                shown.set_if_neq(base_xray);
            }
        }
        let Some((model, attitude, glow)) = wanted else {
            continue;
        };
        let meshes = &model.0;
        let glow = glow.map(|TokenGlow(rgb)| hulls.glow(rgb, &mut hull_materials));
        shown.joints = spawn_joints(&mut commands, anchor, &meshes.rig);
        let skinned = SkinnedMesh {
            inverse_bindposes: meshes.binds.clone(),
            joints: shown.joints.clone(),
        };
        commands.entity(anchor).with_children(|parent| {
            for (mesh, material) in &meshes.parts {
                parent.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    ModelPart(material.clone()),
                    skinned.clone(),
                    NotShadowCaster,
                ));
            }
            parent.spawn((
                Mesh3d(meshes.hull.clone()),
                MeshMaterial3d(hulls.black.clone()),
                skinned.clone(),
                NotShadowCaster,
            ));
            // Its shadow in sites, posed as it is: the whole of it is one mesh.
            parent.spawn((caster.casting(&meshes.hull), skinned.clone()));
            if let Some(glow) = glow {
                parent.spawn((
                    Mesh3d(meshes.hull.clone()),
                    MeshMaterial3d(glow),
                    skinned.clone(),
                    NotShadowCaster,
                ));
            }
            // Through whatever hides it: a faint fill and the outline, in its colour.
            parent.spawn((
                Mesh3d(meshes.skin.clone()),
                MeshMaterial3d(hulls.fill[attitude].clone()),
                skinned.clone(),
                NotShadowCaster,
            ));
            parent.spawn((
                Mesh3d(meshes.skin.clone()),
                MeshMaterial3d(hulls.outline[attitude].clone()),
                skinned,
                NotShadowCaster,
            ));
        });
    }
}
