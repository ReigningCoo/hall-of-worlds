use shared::creature::CreatureKind;

use super::*;

fn eye() -> Shaped {
    let layout = Layout::at_size(CreatureKind::FloatingEye).unwrap();
    let mut eye = Shaped::default();
    details(&mut eye, &layout, &Colours::PLAIN);
    eye
}

#[test]
fn it_looks_the_way_it_faces() {
    let layout = Layout::at_size(CreatureKind::FloatingEye).unwrap();
    let ball = Ball::of(&layout);
    let eye = eye();
    let of = |colour: [u8; 3]| {
        (eye.triangles.iter().zip(&eye.colours))
            .filter(move |(_, painted)| **painted == colour)
            .flat_map(|(face, _)| face)
    };
    // The pupil in front of everything, the hide behind the iris.
    let front = |at: &Vec3| at.z - ball.middle.z;
    let hide = (build(&layout).corners().map(front)).fold(0.0, f32::max);
    assert!(of(PUPIL).all(|at| front(at) > hide));
    assert!(of(INNER).all(|at| front(at) > hide));
    // Its white seen from the side past the lids.
    assert!(of(WHITE).any(|at| front(at) > hide));
}

#[test]
fn its_nerves_trail_clear_of_the_ground() {
    let low = eye().corners().map(|at| at.y).fold(f32::MAX, f32::min);
    assert!(low > 500.0, "{low}");
}
