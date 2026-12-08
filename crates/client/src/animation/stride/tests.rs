use super::*;

const SCALE: f32 = 0.01;

fn walk(walker: &mut Walker, from: f32, step_mm: f32, frames: usize, seconds: f32) -> f32 {
    let mut x = from;
    for _ in 0..frames {
        x += step_mm * SCALE;
        walker.advance(Vec3::new(x, 0.0, 0.0), 0.0, SCALE, 900.0, seconds, false);
    }
    x
}

#[test]
fn the_stride_moves_on_by_distance_not_time() {
    // The same distance at 60 and at 20 frames a second ends at the same phase.
    let mut quick = Walker::new(0.0);
    let mut slow = Walker::new(0.0);
    quick.advance(Vec3::ZERO, 0.0, SCALE, 900.0, 1.0 / 60.0, false);
    slow.advance(Vec3::ZERO, 0.0, SCALE, 900.0, 1.0 / 20.0, false);
    walk(&mut quick, 0.0, 1350.0 / 60.0, 120, 1.0 / 60.0);
    walk(&mut slow, 0.0, 1350.0 / 20.0, 40, 1.0 / 20.0);
    assert!((quick.phase - slow.phase).abs() < 0.03);
    assert!(quick.moving > 0.99 && slow.moving > 0.99);
}

#[test]
fn standing_still_eases_back_to_rest() {
    let mut walker = Walker::new(0.0);
    let x = walk(&mut walker, 0.0, 20.0, 60, 1.0 / 60.0);
    assert!(walker.moving > 0.99);
    let phase = walker.phase;
    walk(&mut walker, x, 0.0, 60, 1.0 / 60.0);
    assert_eq!(walker.moving, 0.0);
    assert!((walker.phase - phase).abs() < 0.05);
}

#[test]
fn a_jump_is_not_a_stride() {
    let mut walker = Walker::new(0.0);
    walker.advance(Vec3::ZERO, 0.0, SCALE, 900.0, 1.0 / 60.0, false);
    walker.advance(
        Vec3::new(500.0, 0.0, 0.0),
        0.0,
        SCALE,
        900.0,
        1.0 / 60.0,
        false,
    );
    assert_eq!((walker.phase, walker.moving), (0.0, 0.0));
}

#[test]
fn turning_on_the_spot_takes_small_steps() {
    let mut walker = Walker::new(0.0);
    for frame in 0..30 {
        let angle = frame as f32 * 0.1;
        walker.advance(Vec3::ZERO, angle, SCALE, 900.0, 1.0 / 60.0, false);
    }
    assert!(walker.phase > 0.0 && walker.moving > 0.0);
}

#[test]
fn quick_four_legs_trot() {
    let mut walker = Walker::new(0.0);
    walk(&mut walker, 0.0, 900.0 * 3.0 / 60.0, 60, 1.0 / 60.0);
    assert!(walker.trot > 0.99);
}
