use super::*;

#[test]
fn a_low_sun_is_raised_and_keeps_its_direction() {
    let low = Vec3::new(0.6, 0.05, -0.79).normalize();
    let shown = capped(low);
    let along = Vec2::new(shown.x, shown.z);
    assert!((along.length() / shown.y - LONGEST).abs() < 1e-4);
    let true_way = Vec2::new(low.x, low.z).normalize();
    assert!(along.normalize().abs_diff_eq(true_way, 1e-5));
    assert!((shown.length() - 1.0).abs() < 1e-5);
}

#[test]
fn a_high_sun_is_left_alone() {
    let high = Vec3::new(0.3, 0.9, 0.2).normalize();
    assert!(capped(high).abs_diff_eq(high, 1e-6));
    assert_eq!(capped(Vec3::ZERO), Vec3::Y);
}

fn run(mut from: Falling, wanted: Falling, seconds: f32) -> Falling {
    for _ in 0..(seconds * 60.0) as u32 {
        from = from.eased(wanted, 1.0 / 60.0);
    }
    from
}

#[test]
fn shadows_turn_a_little_each_hour_without_fading() {
    let taken = Vec3::splat(0.5);
    let from = Falling {
        towards: Vec3::new(0.2, 1.0, 0.0).normalize(),
        taken,
    };
    let wanted = Falling {
        towards: Vec3::Y,
        taken,
    };
    let half_way = run(from, wanted, 0.2);
    assert_eq!(half_way.taken, taken);
    assert!(half_way.towards.x > 0.0 && half_way.towards.x < from.towards.x);
    assert_eq!(run(from, wanted, 2.0), wanted);
}

#[test]
fn another_body_fades_the_shadows_out_then_in() {
    let taken = Vec3::splat(0.5);
    let from = Falling {
        towards: Vec3::new(1.0, 0.5, 0.0).normalize(),
        taken,
    };
    let wanted = Falling {
        towards: Vec3::new(-1.0, 0.5, 0.0).normalize(),
        taken,
    };
    let fading = run(from, wanted, 0.3);
    assert_eq!(fading.towards, from.towards);
    assert!(fading.taken.x < taken.x);
    assert_eq!(run(from, wanted, 2.0), wanted);
}
