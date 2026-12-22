use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::patches_of;
use crate::common::GroundShade;
use crate::dungeon_map::CELL_SIZE;

const NO_MESH: (Vec3, Vec3) = (Vec3::ZERO, Vec3::ZERO);

/// How far a patch reaches from its middle.
fn reach(patch: &super::Patch) -> f32 {
    patch.half.x + patch.soft
}

#[test]
fn a_tree_is_dark_at_its_foot_and_faint_under_its_crown() {
    let place = Transform::from_xyz(2.25 * CELL_SIZE, 5.0, -CELL_SIZE);
    let shade = GroundShade::Tree {
        trunk: 0.1 * CELL_SIZE,
        crown: 1.5 * CELL_SIZE,
    };
    let patches = patches_of(&shade, &place, NO_MESH);
    let [foot, crown] = patches.as_slice() else {
        panic!("a foot and a crown");
    };
    assert_eq!(foot.middle, Vec2::new(2.25, -1.0));
    assert_eq!(crown.middle, foot.middle);
    assert!(foot.dark > crown.dark && reach(foot) < 0.5);
    assert!((reach(crown) - 1.5).abs() < 1e-5);
    // A crown over a roof leaves the room under it alone.
    assert!(crown.outdoors && !foot.outdoors);
}

#[test]
fn a_stump_has_no_crown() {
    let shade = GroundShade::Tree {
        trunk: 3.0,
        crown: 0.0,
    };
    assert_eq!(patches_of(&shade, &Transform::IDENTITY, NO_MESH).len(), 1);
}

/// A chest twice as long as deep, turned a quarter: its patch turns too, and
/// reaches a little past it all round.
#[test]
fn a_blocks_patch_turns_with_it() {
    let shade = GroundShade::Block(Handle::default());
    let round = (
        Vec3::new(-1.0, 0.0, -0.5) * CELL_SIZE,
        Vec3::new(1.0, 1.0, 0.5) * CELL_SIZE,
    );
    let place = Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2));
    let patch = patches_of(&shade, &place, round)[0];
    let out = patch.half + patch.soft;
    assert!(out.y > 1.0 && out.y < 1.3, "{out}");
    assert!(out.x > 0.5 && out.x < 0.8, "{out}");
}

/// Nothing round has a dark rectangle, whose corners would show.
#[test]
fn what_is_round_has_a_round_patch() {
    for shade in [
        GroundShade::Round { radius: 5.0 },
        GroundShade::Tree {
            trunk: 3.0,
            crown: 30.0,
        },
    ] {
        for patch in patches_of(&shade, &Transform::IDENTITY, NO_MESH) {
            assert_eq!(patch.half, Vec2::ZERO);
        }
    }
}
