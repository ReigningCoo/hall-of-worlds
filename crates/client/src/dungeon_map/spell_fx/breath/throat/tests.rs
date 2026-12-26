use super::*;

#[test]
fn the_glow_rises_from_the_body_to_the_mouth() {
    assert_eq!(brightness(0.0, 0.0), 0.0);
    // Seen early at the body, not yet at the mouth.
    assert!(brightness(0.25, 0.0) > 0.15);
    assert_eq!(brightness(0.25, 1.0), 0.0);
    assert!(brightness(0.5, 0.0) > brightness(0.25, 0.0));
    assert!(brightness(1.0, 1.0) > 0.99);
}
