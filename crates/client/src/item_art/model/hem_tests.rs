//! A dressed body's trunk and what is worn on it never move with the forearms or
//! hands, so a hem by the hands stays put when they are raised and no skin shows
//! through it; sleeves still do.

use bevy::mesh::VertexAttributeValues;
use shared::body::Role;
use shared::clothing::{ClothingPiece, Garment, Length, Sleeves, TunicDecoration};
use shared::creature::CreatureKind;
use shared::item::Quality;
use shared::rng::Seed;
use shared::sheet::Appearance;

use super::*;
use crate::common::rig::JointRole;
use crate::item_art::character_look;
use crate::item_art::clothing::ClothingLook;

fn bare() -> Look {
    character_look(
        CreatureKind::Human,
        Default::default(),
        &Appearance::default(),
        &[],
    )
    .expect("a body")
}

/// A person in a thigh-length tunic with these sleeves.
fn in_tunic(sleeves: Sleeves) -> Look {
    let mut form =
        shared::clothing::roll(&mut Seed::new(1).rng(), ClothingPiece::Tunic, Quality::Rare);
    let Garment::Tunic(tunic) = &mut form.garment else {
        panic!("a tunic");
    };
    (tunic.sleeves, tunic.length, tunic.decoration) =
        (sleeves, Length::Thigh, TunicDecoration::None);
    let shape = form.shape();
    let mut look = bare();
    if let Look::Character { worn, .. } = &mut look {
        worn.push(Look::Clothing {
            clothing: ClothingLook::new(form, (shape.width, shape.height)),
            quality: None,
        });
    }
    look
}

/// A built model: each piece's points, each with its place and how much it moves
/// with the forearms and hands; how many pieces the bare body has; the model.
struct Built {
    pieces: Vec<Vec<(Vec3, f32)>>,
    bare: usize,
    model: TokenModel,
}

fn built(look: &Look) -> Built {
    let (mut meshes, mut materials, mut binds) =
        (Assets::default(), Assets::default(), Assets::default());
    let mut models = CreatureModels::default();
    let bare = (models.model(&bare(), &mut meshes, &mut materials, &mut binds))
        .expect("built")
        .0
        .parts
        .len();
    let model = (models.model(look, &mut meshes, &mut materials, &mut binds)).expect("built");
    let rig = &model.0.rig;
    let lower_arm = |joint: u16| {
        let joint = &rig.joints[usize::from(joint)];
        matches!(joint.role, JointRole::Limb(Role::Arm)) && joint.bone > 0
    };
    let pieces = (model.0.parts.iter())
        .map(|(mesh, _)| {
            let mesh = meshes.get(mesh).expect("built");
            let (
                Some(VertexAttributeValues::Float32x3(places)),
                Some(VertexAttributeValues::Uint16x4(joints)),
                Some(VertexAttributeValues::Float32x4(weights)),
            ) = (
                mesh.attribute(Mesh::ATTRIBUTE_POSITION),
                mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX),
                mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT),
            )
            else {
                panic!("skinned");
            };
            (places.iter().zip(joints).zip(weights))
                .map(|((place, joints), weights)| {
                    let arm: f32 = (joints.iter().zip(weights))
                        .filter(|(joint, _)| lower_arm(**joint))
                        .map(|(_, weight)| weight)
                        .sum();
                    (Vec3::from_array(*place), arm)
                })
                .collect()
        })
        .collect();
    Built {
        pieces,
        bare,
        model,
    }
}

#[test]
fn a_tunics_hem_by_the_hands_stays_put_when_they_move() {
    let built = built(&in_tunic(Sleeves::None));
    let worn: Vec<_> = built.pieces[built.bare..].iter().flatten().collect();
    assert!(!worn.is_empty());
    // The hem does hang by the hands, so by place alone it would follow them.
    let hands: Vec<_> = (built.model.0.rig.joints.iter())
        .filter(|joint| matches!(joint.role, JointRole::Limb(Role::Arm)) && joint.bone > 0)
        .collect();
    let near = worn.iter().any(|(place, _)| {
        (hands.iter()).any(|hand| super::bones::distance_to(*place, hand.from, hand.to) < 80.0)
    });
    assert!(near, "no part of the tunic is by the hands");
    for (place, arm) in worn {
        assert_eq!(*arm, 0.0, "at {place:?}");
    }
}

#[test]
fn the_skin_under_it_stays_put_too() {
    let built = built(&in_tunic(Sleeves::None));
    // The first piece is the skin but the arms'.
    for (place, arm) in &built.pieces[0] {
        assert_eq!(*arm, 0.0, "at {place:?}");
    }
    // The arms' own skin moves with them.
    let arms = built.pieces[1..built.bare].iter().flatten();
    assert!(arms.into_iter().any(|(_, arm)| *arm > 0.5));
}

#[test]
fn sleeves_still_move_with_the_forearms() {
    let built = built(&in_tunic(Sleeves::Wrist));
    let worn = built.pieces[built.bare..].iter().flatten();
    assert!(worn.into_iter().any(|(_, arm)| *arm > 0.5));
}

/// The first pieces are the creature's own whatever it wears, as a void creature's
/// skin counts them (`ModelMeshes::body_parts`).
#[test]
fn what_is_worn_comes_after_the_bodys_own_pieces() {
    let body = |look: &Look| {
        let built = pieces::pieces(look).expect("pieces");
        (built.body, built.pieces.len())
    };
    let (own, all) = body(&bare());
    assert_eq!(own, all, "a bare body wears nothing");
    let (dressed, all) = body(&in_tunic(Sleeves::Wrist));
    assert_eq!(dressed, own);
    assert!(all > dressed, "the tunic");
}
