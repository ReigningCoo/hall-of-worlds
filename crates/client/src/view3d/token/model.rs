//! Creatures' 3D models (`common::TokenModel`), standing on the ground in
//! place of their icons, with a black outline and their x-ray.

use bevy::light::NotShadowCaster;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;

use super::{HullMaterials, TokenView, VoidMaterial, VoidMaterials};
use crate::common::{CasterMaterial, ModelMaterial, Rig, Token, TokenGlow, TokenModel, VoidSkin};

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
/// about as tall as the pictures did.
pub const MODEL_SCALE: f32 = 0.0124;

/// What an anchor's model was built as.
#[derive(Clone, PartialEq)]
pub(super) struct Shown {
    model: TokenModel,
    /// Its owner's attitude, for its x-ray's colour.
    attitude: usize,
    glow: Option<TokenGlow>,
    /// Drawn as a void creature (`VoidSkin`).
    void: bool,
}

/// The point on the ground a model stands on, turned about the
/// vertical the way its owner faces (`turn_models`), scaled from millimetres.
/// `shown` is what it was built as; `angle` how far it is
/// turned now, in radians.
#[derive(Component, Default)]
pub struct ModelAnchor {
    pub(super) shown: Option<Shown>,
    pub(super) angle: Option<f32>,
    /// The model's joints on this token, by the index of its rig's (`Rig::joints`),
    /// each a child of its parent joint, the root a child of the anchor.
    pub(super) joints: Vec<Entity>,
}

impl ModelAnchor {
    /// The model shown, if any.
    pub fn model(&self) -> Option<&TokenModel> {
        self.shown.as_ref().map(|shown| &shown.model)
    }

    /// The joint entities of the model shown, in its rig's order: turn one's
    /// `Transform` to pose the model (its rest place is `Rig::rest_local`).
    pub fn joints(&self) -> &[Entity] {
        &self.joints
    }
}

/// What a model's piece is usually drawn with.
#[derive(Clone)]
pub(super) enum Usual {
    /// What it is made of.
    Model(Handle<ModelMaterial>),
    /// A void creature's stars.
    Void(Handle<VoidMaterial>),
}

/// One of a model's pieces, with the material it usually has (`flash` makes it red).
#[derive(Component)]
pub struct ModelPart(pub(super) Usual);

/// What decides how an owner's model is drawn.
type Look = (
    &'static Token,
    Option<&'static TokenModel>,
    Option<&'static TokenGlow>,
    Has<VoidSkin>,
);

/// Shows each token owner's `TokenModel` on its anchor, rebuilding it when the model or
/// how its owner feels changes, and taking it away when there is none.
pub fn sync_models(
    mut commands: Commands,
    (mut hulls, caster, stars): (
        ResMut<HullMaterials>,
        Res<CasterMaterial>,
        Res<VoidMaterials>,
    ),
    mut hull_materials: ResMut<Assets<super::hull::HullMaterial>>,
    owners: Query<Look>,
    views: Query<&TokenView>,
    mut anchors: Query<(Entity, &mut ModelAnchor, &ChildOf)>,
) {
    for (anchor, mut shown, child_of) in &mut anchors {
        let Ok(view) = views.get(child_of.parent()) else {
            continue;
        };
        let wanted = owners
            .get(view.owner)
            .ok()
            .and_then(|(token, model, glow, void)| {
                Some(Shown {
                    model: model?.clone(),
                    attitude: token.attitude as usize,
                    glow: glow.copied(),
                    void,
                })
            });
        if shown.shown == wanted {
            continue;
        }
        commands.entity(anchor).despawn_children();
        shown.shown = wanted.clone();
        shown.joints.clear();
        let Some(Shown {
            model,
            attitude,
            glow,
            void,
        }) = wanted
        else {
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
            for (at, (mesh, material)) in meshes.parts.iter().enumerate() {
                let mut piece =
                    parent.spawn((Mesh3d(mesh.clone()), skinned.clone(), NotShadowCaster));
                if void && (at < meshes.body_parts || stars.worn) {
                    let stars = stars.stars.clone();
                    piece.insert((MeshMaterial3d(stars.clone()), ModelPart(Usual::Void(stars))));
                } else {
                    piece.insert((
                        MeshMaterial3d(material.clone()),
                        ModelPart(Usual::Model(material.clone())),
                    ));
                }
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
