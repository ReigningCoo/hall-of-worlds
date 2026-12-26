use super::*;

#[test]
fn a_heap_is_low_and_wide_and_every_triangle_faces_out() {
    let (lit, for_outline) = heap_models();
    let (height, radius) = heap_units();
    assert!(height < radius / 2.0);
    assert_eq!(lit.positions.len(), for_outline.normals.len());
    assert_eq!(lit.positions.len(), lit.uvs.len());
    for triangle in lit.indices.chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|n| Vec3::from(lit.positions[triangle[n] as usize]));
        let normal = Vec3::from(lit.normals[triangle[0] as usize]);
        let facing = (b - a).cross(c - a);
        // The mound's middle ring is a point: its triangles may be flat.
        if facing.length() > 1e-4 {
            assert!(facing.dot(normal) > 0.0, "{triangle:?}");
        }
    }
    for [x, y, z] in lit.positions {
        assert!(y > -COIN && y < height + COIN);
        assert!(x.hypot(z) < radius * 1.4);
    }
}
