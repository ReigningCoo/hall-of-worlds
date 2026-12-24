use shared::creature::CreatureKind;

use super::super::on_ground;
use super::*;

/// It is hit and blocks as its layout says, so it must look about that big.
#[test]
fn it_is_about_as_big_as_its_layout() {
    for kind in [CreatureKind::Ooze, CreatureKind::Slime] {
        let layout = Layout::at_size(kind).unwrap();
        let mass = Mass::of(&layout);
        let body = build(&layout);
        let out = |at: &Vec3| Vec2::new(at.x, at.z).length();
        let wide = body.corners().map(out).fold(0.0, f32::max);
        assert!((0.9..1.15).contains(&(wide / mass.half)), "{kind:?} {wide}");
        let top = body.corners().map(|at| at.y).fold(0.0, f32::max);
        assert!((top - mass.high).abs() < 1.0, "{kind:?} {top}");
        assert!(body.corners().all(on_ground), "{kind:?}");
    }
}

#[test]
fn all_of_it_faces_outwards() {
    for kind in [CreatureKind::Ooze, CreatureKind::Slime] {
        let layout = Layout::at_size(kind).unwrap();
        let mass = Mass::of(&layout);
        for [a, b, c] in build(&layout).triangles {
            let facing = (b - a).cross(c - a);
            let inside = Vec3::Y * (a.y * 0.7).min(mass.high * 0.6);
            assert!(facing.dot(a - inside) > 0.0, "{kind:?} {a}");
        }
    }
}

#[test]
fn what_it_has_caught_shows() {
    for kind in [CreatureKind::Ooze, CreatureKind::Slime] {
        let layout = Layout::at_size(kind).unwrap();
        let mut caught = Shaped::default();
        details(&mut caught, &layout, &Colours::PLAIN);
        assert!(caught.triangles.len() > 100, "{kind:?}");
        assert_eq!(caught.triangles.len(), caught.colours.len());
    }
}
