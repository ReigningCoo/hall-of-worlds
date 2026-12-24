use bevy::prelude::*;

use super::DoorSigns;

#[test]
fn a_ray_through_a_sign_finds_its_door() {
    let sign = |x: f32, z: f32| Transform {
        translation: Vec3::new(x, 1.0, z),
        scale: Vec3::splat(2.0),
        ..default()
    };
    let signs = DoorSigns(vec![
        (3, sign(0.0, -5.0)),
        (4, sign(0.0, 0.0)),
        (5, sign(9.0, 0.0)),
    ]);
    let along = |x, y| Ray3d::new(Vec3::new(x, y, 10.0), Dir3::NEG_Z);
    assert_eq!(signs.hit(along(0.3, 2.5)), Some(4), "the nearer of two");
    assert_eq!(signs.hit(along(9.0, 1.1)), Some(5));
    assert_eq!(signs.hit(along(0.0, 0.5)), None, "under its foot");
    assert_eq!(signs.hit(along(2.0, 2.0)), None, "beside it");
    let away = Ray3d::new(Vec3::new(0.0, 2.0, 10.0), Dir3::Z);
    assert_eq!(signs.hit(away), None);
}
