use super::*;

#[test]
fn no_picture_reaches_its_edge() {
    for solid in [|at: Vec2| soft(at.length()), billow] {
        for n in 0..64 {
            let round = Vec2::from_angle(n as f32 * 0.1);
            assert!(solid(round) < 0.01);
        }
        assert!(solid(Vec2::ZERO) > 0.2);
    }
}
