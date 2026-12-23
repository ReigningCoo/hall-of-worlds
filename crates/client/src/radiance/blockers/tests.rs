use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::mesh_of;
use crate::dungeon_map::radiance_floors::Blocker;

/// The corners' `x` and `z` of a mesh, lowest and highest.
fn spread(mesh: &Mesh) -> (Vec2, Vec2) {
    let Some(VertexAttributeValues::Float32x3(places)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no positions");
    };
    let at = places.iter().map(|&[x, y, _]| Vec2::new(x, -y));
    (
        at.clone().reduce(Vec2::min).expect("a corner"),
        at.reduce(Vec2::max).expect("a corner"),
    )
}

fn blocker(low: Vec2, high: Vec2) -> Blocker {
    Blocker {
        low,
        high,
        colour: Vec3::ONE,
        under_sky: false,
    }
}

#[test]
fn a_thin_thing_is_widened_to_the_least_round_its_middle() {
    let thin = blocker(Vec2::new(9.0, 19.0), Vec2::new(11.0, 21.0));
    let mesh = mesh_of(&[thin], 6.0, |_| [0.0; 4]);
    assert_eq!(spread(&mesh), (Vec2::new(7.0, 17.0), Vec2::new(13.0, 23.0)));
}

#[test]
fn a_wide_thing_keeps_its_size() {
    let (low, high) = (Vec2::new(0.0, 0.0), Vec2::new(40.0, 16.0));
    let mesh = mesh_of(&[blocker(low, high)], 6.0, |_| [0.0; 4]);
    assert_eq!(spread(&mesh), (low, high));
}
