use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::hall::{GateDesign, GatePlace};

use super::detail::Detail;
use super::moulding::{BAND_FROM, BAND_TO, rails, ways_round};
use super::outline::{angle, crossing, outline};
use super::profile::{HALF_OPENING, SPRING, height, jamb, top};
use super::{BAND, BEAD, GateModel, STONE};

#[test]
fn every_design_stands_inside_its_size() {
    for design in GateDesign::ALL {
        let (half, highest) = GateModel::size(design);
        for frame in [GateModel::frame(design), GateModel::far_frame(design)] {
            let (mut widest, mut top_of_it) = (0.0_f32, 0.0_f32);
            for (corners, _) in frame.triangles() {
                for p in corners {
                    assert!(p.is_finite() && p.y >= 0.0, "{design:?} {p}");
                    widest = widest.max(p.x.abs());
                    top_of_it = top_of_it.max(p.y);
                }
            }
            assert!((widest - half).abs() < 1e-4, "{design:?} {widest}");
            assert!((top_of_it - highest).abs() < 0.01, "{design:?} {top_of_it}");
        }
        assert!(jamb(design) <= HALF_OPENING && height(design) > SPRING);
    }
}

#[test]
fn faces_turn_the_way_they_say() {
    for design in GateDesign::ALL {
        for model in [
            GateModel::frame(design),
            GateModel::far_frame(design),
            GateModel::runes(design, GatePlace::from_number(9).code()),
        ] {
            for (i, (corners, _)) in model.triangles().enumerate() {
                let [a, b, c] = corners;
                let face = (b - a).cross(c - a).normalize();
                for normal in &model.normals[i * 3..i * 3 + 3] {
                    assert!((normal.length() - 1.0).abs() < 1e-3, "{design:?}");
                    // Smoothed ones lean from their own face, never away.
                    assert!(
                        face.dot(*normal) > 0.5,
                        "{design:?} {} {corners:?}",
                        face.dot(*normal)
                    );
                }
            }
        }
    }
}

/// The frame without its plinths and caps has no gaps: every edge off the
/// ground is shared by two faces going opposite ways along it.
#[test]
fn the_mouldings_have_no_gaps() {
    let key = |p: Vec3| (p * 20_000.0).round().as_ivec3();
    let details = [Detail::Near, Detail::Far];
    for (design, detail) in (GateDesign::ALL.into_iter()).flat_map(|d| details.map(|at| (d, at))) {
        let mut model = GateModel::default();
        super::frame::mouldings(&mut model, design, detail);
        let mut edges: HashMap<(IVec3, IVec3), i32> = HashMap::default();
        for (corners, _) in model.triangles() {
            for i in 0..3 {
                let (from, to) = (key(corners[i]), key(corners[(i + 1) % 3]));
                if from == to || (from.y == 0 && to.y == 0) {
                    continue;
                }
                *edges.entry((from, to)).or_default() += 1;
                *edges.entry((to, from)).or_default() -= 1;
            }
        }
        let open = edges.values().filter(|&&count| count != 0).count();
        assert_eq!(open, 0, "{design:?} {detail:?}");
    }
}

#[test]
fn the_opening_stays_clear() {
    // Nothing of the frame stands in the opening but the plinths' and caps'
    // edges, so its width stays the owner's.
    for design in GateDesign::ALL {
        let edge = top(design);
        for (corners, _) in GateModel::frame(design).triangles() {
            for p in corners {
                let at = Vec2::new(p.x, p.y - SPRING);
                if at.y > 0.03 {
                    let clear = crossing(&edge, angle(at)).length();
                    assert!(at.length() > clear - 1e-3, "{design:?} {p}");
                } else {
                    assert!(p.x.abs() > jamb(design) - 0.031, "{design:?} {p}");
                }
            }
        }
    }
}

#[test]
fn the_rails_never_cross() {
    // Each rail over the front is at least as far out as the one before it.
    for design in GateDesign::ALL {
        let ways = ways_round(design, Detail::Near);
        let rails = rails(Detail::Near);
        let over: Vec<Vec<Vec2>> = rails.iter().map(|rail| rail.over(design, &ways)).collect();
        for pair in over[..rails.len() / 2].windows(2) {
            for (inner, outer) in pair[0].iter().zip(&pair[1]) {
                assert!(outer.length() > inner.length() - 1e-4, "{design:?}");
            }
        }
    }
}

#[test]
fn only_the_arch_has_a_band() {
    for design in GateDesign::ALL {
        for (corners, colour) in GateModel::frame(design).triangles() {
            assert!([STONE, BAND, BEAD].contains(&colour));
            if colour != STONE {
                assert!(corners.iter().all(|p| p.y >= SPRING - 1e-4), "{design:?}");
            }
        }
    }
}

/// How far a rune's black outline may go under the beads.
const TUCKED: f32 = 0.01;

#[test]
fn runes_stay_on_their_band() {
    for design in GateDesign::ALL {
        let place = GatePlace::from_number(175_562_835);
        let runes = GateModel::runes(design, place.code());
        assert!(runes.triangles().count() > 0);
        let (inner, outer) = (
            outline(design, BAND_FROM - TUCKED),
            outline(design, BAND_TO + TUCKED),
        );
        for (corners, _) in runes.triangles() {
            for p in corners {
                let at = Vec2::new(p.x, p.y - SPRING);
                assert!(at.y > 0.0, "{design:?} {p}");
                let (from, to) = (
                    crossing(&inner, angle(at)).length(),
                    crossing(&outer, angle(at)).length(),
                );
                assert!(
                    (from..to).contains(&at.length()),
                    "{design:?} {p}: {} in {from} to {to}",
                    at.length()
                );
            }
        }
    }
}

#[test]
fn a_gate_is_cheap_to_draw() {
    // Some 150 stand in the Hall at once, about 14 of them near.
    for design in GateDesign::ALL {
        let near = GateModel::frame(design).triangles().count();
        let far = GateModel::far_frame(design).triangles().count();
        println!("{design:?}: {near} near, {far} far");
        let corners = GateModel::far_frame(design).mesh(1.0).count_vertices();
        println!("{corners} corners far");
        assert!(corners < far * 2, "{design:?}: {corners}");
        assert!(near < 3000, "{design:?}: {near}");
        assert!(far < 900, "{design:?}: {far}");
    }
}
