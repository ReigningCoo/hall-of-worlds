use super::*;

fn passer(x: f32) -> Passer {
    Passer {
        at: Vec2::new(x, 0.0),
        radius: 5.0,
        strength: 1.0,
    }
}

fn light(reach: u32, sight: bool) -> Moving {
    Moving {
        place: Vec2::ZERO,
        colour: Vec3::ONE,
        reach,
        sight,
    }
}

/// Past the most, the furthest from the view's middle are left out.
#[test]
fn the_nearest_throw_shadows() {
    let passers: Vec<Passer> = (0..40).rev().map(|i| passer(i as f32)).collect();
    let params = PasserParams::new(&passers, &[light(6, false)], Vec2::ZERO, 6.0);
    assert_eq!(params.count.x, MOST_PASSERS as f32);
    assert_eq!((params.circles[0].x, params.circles[31].x), (0.0, 31.0));
    assert_eq!(params.lights[0].x, u32::MAX);
}

/// Each light has only the creatures near it, and Darkvision none.
#[test]
fn lights_know_who_is_near() {
    let passers = [
        passer(2.0),
        passer(8.0 * CELL_SIZE),
        passer(10.0 * CELL_SIZE),
    ];
    let lights = [light(6, false), light(10, false), light(10, true)];
    let params = PasserParams::new(&passers, &lights, Vec2::ZERO, 6.0);
    assert_eq!(params.lights.map(|it| it.x)[..4], [0b011, 0b111, 0, 0]);
    let params = PasserParams::new(&passers, &lights[2..], Vec2::ZERO, 6.0);
    assert_eq!(params.count.x, 0.0);
}
