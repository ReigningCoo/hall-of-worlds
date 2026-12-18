//! Tack's pictures (companions' home plan PR 9, `shared::tack`): a collar
//! with its pouch, a pack belt with a pouch either side, a saddle with its
//! girth and saddlebags, in its leather's colour. On a beast's model it is
//! drawn by `body::tack_on`.

use bevy::prelude::*;

use super::Part;
use super::colours::material;
use shared::tack::{Tack, TackForm};

/// Its parts (`Look::Tack`), against the picture's `VIEW_WIDTH` of 2.5.
pub(super) fn tack_parts(
    form: &TackForm,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let [r, g, b] = super::body::tack_colour(form);
    let leather = materials.add(material([r, g, b]));
    let dark = materials.add(material([r / 2, g / 2, b / 2]));
    let mut part = |mesh: Mesh, material: &Handle<StandardMaterial>, transform: Transform| Part {
        mesh: meshes.add(mesh),
        material: material.clone(),
        transform,
    };
    // Built lying flat, as the pictures' camera looks down on it (`y` up
    // towards it, `-z` up the picture).
    let ring = |major: f32, wide: f32| Torus::new(major - wide, major + wide).mesh().build();
    match form.tack {
        Tack::Collar => vec![
            part(ring(0.8, 0.12), &leather, Transform::default()),
            part(
                Cuboid::new(0.55, 0.2, 0.45).into(),
                &dark,
                Transform::from_xyz(0.0, 0.1, 0.85),
            ),
        ],
        Tack::Belt => vec![
            part(
                ring(0.9, 0.1),
                &leather,
                Transform::from_scale(Vec3::new(1.3, 1.0, 0.7)),
            ),
            part(
                Cuboid::new(0.4, 0.3, 0.55).into(),
                &dark,
                Transform::from_xyz(-1.15, 0.1, 0.0),
            ),
            part(
                Cuboid::new(0.4, 0.3, 0.55).into(),
                &dark,
                Transform::from_xyz(1.15, 0.1, 0.0),
            ),
        ],
        Tack::Saddle => vec![
            part(
                Sphere::new(0.7).into(),
                &leather,
                Transform::from_xyz(0.0, 0.2, 0.0).with_scale(Vec3::new(0.9, 0.35, 1.3)),
            ),
            // The girth across under it.
            part(
                Cuboid::new(2.2, 0.06, 0.25).into(),
                &dark,
                Transform::default(),
            ),
            part(
                Cuboid::new(0.45, 0.35, 0.7).into(),
                &dark,
                Transform::from_xyz(-0.95, 0.1, 0.6),
            ),
            part(
                Cuboid::new(0.45, 0.35, 0.7).into(),
                &dark,
                Transform::from_xyz(0.95, 0.1, 0.6),
            ),
        ],
    }
}
