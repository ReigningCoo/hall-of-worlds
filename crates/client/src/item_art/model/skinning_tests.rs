//! Every model is skinned whole: every vertex moves with joints its rig has, by
//! weights adding up to one, corners in one place alike, and what is held moving
//! with the hand alone.

use std::collections::HashMap;

use bevy::mesh::VertexAttributeValues;
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use shared::creature::{CreatureKind, Size};
use shared::ranged::roll_design;
use shared::rng::Seed;
use shared::sheet::Appearance;

use super::*;
use crate::item_art::{RangedLook, character_look};

type Built = (
    TokenModel,
    Assets<Mesh>,
    Assets<SkinnedMeshInverseBindposes>,
);

fn built(look: &Look) -> Option<Built> {
    let (mut meshes, mut materials, mut binds) =
        (Assets::default(), Assets::default(), Assets::default());
    let model = CreatureModels::default().model(look, &mut meshes, &mut materials, &mut binds)?;
    Some((model, meshes, binds))
}

/// A mesh's places, joint indices and weights.
fn skinning(mesh: &Mesh) -> Vec<([f32; 3], [u16; 4], [f32; 4])> {
    let Some(VertexAttributeValues::Float32x3(places)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no places");
    };
    let Some(VertexAttributeValues::Uint16x4(joints)) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
    else {
        panic!("no joints");
    };
    let Some(VertexAttributeValues::Float32x4(weights)) =
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
    else {
        panic!("no weights");
    };
    assert_eq!(places.len(), joints.len());
    assert_eq!(places.len(), weights.len());
    (places.iter().zip(joints).zip(weights))
        .map(|((place, joint), weight)| (*place, *joint, *weight))
        .collect()
}

/// Every mesh of a model: its pieces, the hull and the skin.
fn every_mesh<'a>(model: &'a TokenModel, meshes: &'a Assets<Mesh>) -> Vec<&'a Mesh> {
    let model = &model.0;
    (model.parts.iter().map(|(mesh, _)| mesh))
        .chain([&model.hull, &model.skin])
        .map(|handle| meshes.get(handle).expect("built"))
        .collect()
}

#[test]
fn every_vertex_of_every_kinds_model_moves_with_its_rigs_joints() {
    for kind in CreatureKind::ALL {
        let look = character_look(kind, Default::default(), &Appearance::default(), &[]);
        let Some((model, meshes, binds)) = look.as_ref().and_then(built) else {
            continue;
        };
        let rig = &model.0.rig;
        assert!(!rig.joints.is_empty(), "{kind:?}");
        // Bevy's uniform buffers on WebGL 2 hold 256 joints.
        assert!(rig.joints.len() <= 256, "{kind:?}");
        let binds = binds.get(&model.0.binds).expect("bind poses");
        assert_eq!(binds.len(), rig.joints.len(), "{kind:?}");
        for mesh in every_mesh(&model, &meshes) {
            for (place, joints, weights) in skinning(mesh) {
                let total: f32 = weights.iter().sum();
                assert!((total - 1.0).abs() < 1e-4, "{kind:?} at {place:?}: {total}");
                for (joint, weight) in joints.iter().zip(weights) {
                    assert!(weight >= 0.0, "{kind:?}");
                    assert!(
                        weight == 0.0 || usize::from(*joint) < rig.joints.len(),
                        "{kind:?}: joint {joint}"
                    );
                }
            }
        }
    }
}

/// A person holding a longbow (in the left hand, `held.rs`).
fn archer(kind: CreatureKind) -> Look {
    let mut look =
        character_look(kind, Default::default(), &Appearance::default(), &[]).expect("a body");
    let mut rng = Seed::new(3).derive("archer").rng();
    let form = roll_design(
        &mut rng,
        shared::ranged::Design::Longbow,
        Size::Medium,
        None,
    );
    let bow = Look::Ranged {
        ranged: RangedLook {
            form: form.expect("made"),
            cells: (1, 7),
        },
        quality: None,
    };
    if let Look::Character { worn, .. } = &mut look {
        worn.push(bow);
    }
    look
}

#[test]
fn corners_in_one_place_move_alike() {
    for kind in [CreatureKind::Human, CreatureKind::Centaur] {
        let (model, meshes, _) = built(&archer(kind)).expect("built");
        for mesh in every_mesh(&model, &meshes) {
            let mut seen: HashMap<[u32; 3], ([u16; 4], [f32; 4])> = HashMap::new();
            for (place, joints, weights) in skinning(mesh) {
                let key = place.map(f32::to_bits);
                let first = *seen.entry(key).or_insert((joints, weights));
                assert_eq!(first, (joints, weights), "{kind:?} at {place:?}");
            }
        }
    }
}

#[test]
fn what_is_held_moves_with_the_hand_alone() {
    for (kind, hand) in [
        (CreatureKind::Human, "arm.left.2"),
        (CreatureKind::Centaur, "upper.arm.left.2"),
    ] {
        let bare = built(
            &character_look(kind, Default::default(), &Appearance::default(), &[]).expect("a body"),
        )
        .expect("built");
        let (model, meshes, _) = built(&archer(kind)).expect("built");
        let names: Vec<String> = model.0.rig.joints.iter().map(|j| j.name()).collect();
        let hand = model
            .0
            .rig
            .named(hand)
            .unwrap_or_else(|| panic!("{names:?}"));
        // The bow's pieces are those past the bare body's.
        let held = &model.0.parts[bare.0.0.parts.len()..];
        assert!(!held.is_empty(), "{kind:?}");
        for (mesh, _) in held {
            // Corner by corner, its bounds' last.
            let mesh = (meshes.get(mesh).expect("built").clone()).with_duplicated_vertices();
            let real = skinning(&mesh).len() - 9;
            for (_, joints, weights) in skinning(&mesh).into_iter().take(real) {
                assert_eq!(usize::from(joints[0]), hand, "{kind:?}");
                assert_eq!(weights[0], 1.0, "{kind:?}");
            }
        }
    }
}

/// Every vertex's body part (`common::ATTRIBUTE_BODY_PART`) of every kind's
/// model is within the 128 a hit's flash marks, a centipede's many legs too.
#[test]
fn every_body_part_fits_a_flash() {
    use crate::common::ATTRIBUTE_BODY_PART;
    for kind in CreatureKind::ALL {
        let look = character_look(kind, Default::default(), &Appearance::default(), &[]);
        let Some((model, meshes, _)) = look.as_ref().and_then(built) else {
            continue;
        };
        for mesh in every_mesh(&model, &meshes) {
            let Some(VertexAttributeValues::Uint32(parts)) = mesh.attribute(ATTRIBUTE_BODY_PART)
            else {
                continue;
            };
            assert!(parts.iter().all(|&part| part < 128), "{kind:?}");
        }
    }
}

#[test]
fn a_giant_centipedes_rig_has_fourteen_legs() {
    let look = character_look(
        CreatureKind::GiantCentipede,
        Default::default(),
        &Appearance::default(),
        &[],
    )
    .expect("a body");
    let (model, _, _) = built(&look).expect("built");
    let legs = (model.0.rig.joints.iter())
        .filter(|joint| {
            joint.role == crate::common::rig::JointRole::Limb(shared::body::Role::JointedLeg)
        })
        .filter(|joint| joint.bone == 0)
        .count();
    assert_eq!(legs, 14);
}
