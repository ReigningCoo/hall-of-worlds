use bevy::prelude::*;
use shared::body::{Role, Side};

use super::super::body::Chain;
use super::lag;

fn leg(side: Side, nth: usize) -> Chain {
    Chain {
        joints: vec![0],
        role: Role::JointedLeg,
        side,
        nth,
        upper: false,
        sprawl: false,
        reach: 300.0,
        out: Vec3::X,
    }
}

#[test]
fn a_centipedes_legs_ripple_in_one_wave_the_sides_half_a_stride_apart() {
    let pairs = 7;
    for nth in 0..pairs - 1 {
        let (this, next) = (
            lag(&leg(Side::Left, nth), 0.0, false, pairs),
            lag(&leg(Side::Left, nth + 1), 0.0, false, pairs),
        );
        assert!((next - this - 1.0 / pairs as f32).abs() < 1e-5);
        let across = lag(&leg(Side::Right, nth), 0.0, false, pairs);
        assert!((across - this - 0.5).abs() < 1e-5);
    }
}

#[test]
fn four_pairs_still_alternate_along_each_side() {
    let first = lag(&leg(Side::Left, 0), 0.0, false, 4);
    let second = lag(&leg(Side::Left, 1), 0.0, false, 4);
    assert!(((second - first) - 0.56).abs() < 1e-5);
}
