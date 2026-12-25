use super::*;

/// A flat piece from its corners, `x` east and `z` south.
fn piece(corners: [(f32, f32); 4]) -> [Vec3; 4] {
    corners.map(|(x, z)| Vec3::new(x, 0.0, z))
}

/// Each triangle's size as seen from above: below 0 if turned over.
fn triangles(positions: [Vec3; 4]) -> [f32; 2] {
    let [a, b, c, d] = order(positions, Vec3::Y).map(|corner| positions[corner]);
    [(b, c), (c, d)].map(|(b, c)| (b - a).cross(c - a).y / 2.0)
}

/// Wherever the dent is, and whichever way round the corners go, both
/// triangles face up and together are just the piece.
#[test]
fn dented_pieces_are_cut_from_the_dent() {
    let dart = [(0.0, 0.0), (0.0, 4.0), (1.0, 1.0), (4.0, 0.0)];
    for dent in 0..4 {
        let mut corners = dart;
        corners.rotate_left(dent);
        for _ in 0..2 {
            let [one, other] = triangles(piece(corners));
            assert!(one > 0.0 && other > 0.0, "{corners:?}: {one} {other}");
            assert!((one + other - 4.0).abs() < 1.0e-4, "{corners:?}");
            corners.reverse();
        }
    }
}

/// A piece without a dent is cut from its first corner, or from its last if
/// it is turned round.
#[test]
fn plain_pieces_are_cut_as_they_come() {
    let up = piece([(0.0, 0.0), (0.0, 1.0), (2.0, 1.5), (2.0, 0.0)]);
    assert_eq!(order(up, Vec3::Y), [0, 1, 2, 3]);
    assert_eq!(order(up, Vec3::NEG_Y), [3, 2, 1, 0]);
    // With two corners in one place, as round a cell's middle.
    let fan = piece([(1.0, 0.0), (0.7, 0.7), (0.0, 0.0), (0.0, 0.0)]);
    assert!(triangles(fan).iter().all(|&size| size >= 0.0));
}

/// A piece crossing over itself has a triangle turned over either way: the
/// smaller one it is.
#[test]
fn crossed_pieces_take_the_better_cut() {
    let crossed = [(0.0, 0.0), (0.0, 2.0), (2.0, 2.0), (-0.2, 1.0)];
    for start in 0..4 {
        let mut corners = crossed;
        corners.rotate_left(start);
        let positions = piece(corners);
        let found = order(positions, Vec3::Y);
        let [a, b, c, d] = found;
        let other = worst(positions, [b, c, d, a], Vec3::Y);
        let taken = worst(positions, found, Vec3::Y);
        assert!(
            taken < 0.0 && taken >= other,
            "{corners:?}: {taken} {other}"
        );
    }
}
