use super::*;

#[test]
fn the_copy_nearest_is_across_the_seam() {
    assert_eq!(nearest_copy(10, 20, 1000), 10);
    assert_eq!(nearest_copy(10, 990, 1000), 1010);
    assert_eq!(nearest_copy(990, 5, 1000), -10);
    assert_eq!(nearest_copy(10, -1995, 1000), -1990);
}
