use super::*;

#[test]
fn a_whole_piece_has_the_tag_of_one_never_told() {
    assert_eq!(tag_of(1.0), MeshTag::default().value);
    assert_eq!(tag_of(0.0), 255);
    assert!(tag_of(0.7) < tag_of(0.3));
}
