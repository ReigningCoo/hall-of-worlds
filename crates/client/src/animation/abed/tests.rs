use shared::creature::CreatureKind;
use shared::furniture::{Bed, Furniture, Material, Wood};

use super::*;
use crate::item_art::rig_for_tests;

fn single(facing: Way) -> Piece {
    Piece {
        at: (0, 0),
        size: (1, 2),
        facing,
        material: Material::Wood(Wood::Oak),
        furniture: Furniture::Bed { bed: Bed::Single },
    }
}

/// Where every joint is in bed, in cells from the bed's north-west corner, for
/// a model turned by `angle` whose owner stands beside it at `at`.
fn placed(kind: CreatureKind, bed: Piece, angle: f32, at: (i64, i64)) -> Vec<(JointRole, Vec3)> {
    let rig = rig_for_tests(kind);
    let rest = Pose::rest(rig.joints.len());
    let lying = Abed { bed, risen: 0.0 };
    let pose = abed(&rest, (&rig, &Body::of(&rig)), &lying, (angle, at)).expect("lies in it");
    let mut on: Vec<Mat4> = Vec::new();
    for (index, joint) in rig.joints.iter().enumerate() {
        let lift = joint.parent.map_or(pose.lift, |_| Vec3::ZERO);
        let local =
            Mat4::from_rotation_translation(pose.turns[index], rig.rest_local(index) + lift);
        on.push(joint.parent.map_or(local, |up| on[up] * local));
    }
    let owner = Vec3::new(at.0 as f32 + 0.5, 0.0, at.1 as f32 + 0.5);
    (rig.joints.iter().zip(on))
        .map(|(joint, on)| {
            let spot = Quat::from_rotation_y(angle) * on.to_scale_rotation_translation().2;
            (joint.role, spot * MODEL_SCALE / CELL_SIZE + owner)
        })
        .collect()
}

#[test]
fn people_lie_on_the_bed_with_their_heads_on_the_pillow_however_they_face() {
    let up = |bed: Piece| Piece {
        size: (bed.size.1, bed.size.0),
        ..bed
    };
    let beds = [
        (single(Way::South), (1, 1), 0.0),
        (single(Way::North), (-1, 0), 2.0),
        (up(single(Way::East)), (1, 1), -1.0),
        (up(single(Way::West)), (0, -1), 3.0),
    ];
    for kind in [
        CreatureKind::Human,
        CreatureKind::Dwarf,
        CreatureKind::Kobold,
    ] {
        for (bed, at, angle) in beds {
            let joints = placed(kind, bed, angle, at);
            let (wide, deep) = (f32::from(bed.size.0), f32::from(bed.size.1));
            for &(role, spot) in &joints {
                let on = (0.0..wide).contains(&spot.x) && (0.0..deep).contains(&spot.z);
                let high = (0.25..0.7).contains(&spot.y);
                assert!(on && high, "{kind:?} {:?} {role:?} {spot}", bed.facing);
            }
            let head = joints.iter().find(|(role, _)| *role == JointRole::Head);
            let head = head.expect("a head").1;
            let along = match bed.facing {
                Way::South => head.z,
                Way::North => deep - head.z,
                Way::East => head.x,
                Way::West => wide - head.x,
            };
            assert!(
                (0.0..0.8).contains(&along),
                "{kind:?} {:?} {head}",
                bed.facing
            );
        }
    }
}

#[test]
fn risen_they_stand_as_they_would() {
    let rig = rig_for_tests(CreatureKind::Human);
    let rest = Pose::rest(rig.joints.len());
    let bed = Abed {
        bed: single(Way::South),
        risen: 1.0,
    };
    let pose = abed(&rest, (&rig, &Body::of(&rig)), &bed, (0.5, (1, 0))).unwrap();
    assert!(pose.lift.length() < 1e-2);
    assert!(
        pose.turns
            .iter()
            .all(|turn| turn.angle_between(Quat::IDENTITY) < 1e-2)
    );
}

#[test]
fn a_beast_stands_by_its_bed() {
    let rig = rig_for_tests(CreatureKind::Wolf);
    let rest = Pose::rest(rig.joints.len());
    let bed = Abed {
        bed: single(Way::South),
        risen: 0.0,
    };
    assert!(abed(&rest, (&rig, &Body::of(&rig)), &bed, (0.0, (1, 0))).is_none());
}
