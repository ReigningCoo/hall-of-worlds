use super::*;

#[test]
fn puffs_end_between_the_lines_the_server_gave() {
    let ends = [Vec3::ZERO, Vec3::X * 2.0, Vec3::X * 6.0];
    assert_eq!(end_at(&ends, 0.0), Some(Vec3::ZERO));
    assert_eq!(end_at(&ends, 0.25), Some(Vec3::X));
    assert_eq!(end_at(&ends, 0.75), Some(Vec3::X * 4.0));
    assert_eq!(end_at(&ends, 1.0), Some(Vec3::X * 6.0));
    // Only one line of it seen, or none.
    assert_eq!(end_at(&ends[..1], 0.9), Some(Vec3::ZERO));
    assert_eq!(end_at(&[], 0.5), None);
}
