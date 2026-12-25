use super::*;

/// A crow's reach and height, in its millimetres.
const CROW: (f32, f32) = (200.0, 350.0);

#[test]
fn a_flyers_box_is_where_it_is_drawn() {
    let at = Vec3::new(3.0, 1.0, -2.0);
    let standing = UprightBox::of(at, CROW, 0.0, None);
    assert_eq!(standing.feet, at);
    let flying = UprightBox::of(at, CROW, 1500.0, None);
    assert_eq!((flying.half, flying.tall), (standing.half, standing.tall));
    assert_eq!(flying.feet, at + Vec3::Y * 1500.0 * MODEL_SCALE);
    // Wholly above where it would stand.
    assert!(flying.feet.y > standing.feet.y + standing.tall);
}

#[test]
fn a_body_is_low_and_long_on_the_ground() {
    let lying = Lying {
        lift: 100.0,
        shift: 175.0,
        thick: 200.0,
        flat: false,
        fell: None,
    };
    let body = UprightBox::of(Vec3::ZERO, (100.0, 350.0), 0.0, Some(&lying));
    assert_eq!(body.half, 175.0 * MODEL_SCALE);
    assert_eq!(body.tall, 200.0 * MODEL_SCALE);
    assert_eq!(body.feet, Vec3::NEG_Y * 100.0 * MODEL_SCALE);
}
