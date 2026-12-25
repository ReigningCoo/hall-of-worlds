use super::*;

#[test]
fn a_broken_gate_lights_less_until_it_is_whole() {
    assert_eq!(radius(0.0), DARK_RADIUS);
    assert!(radius(0.9) < GATE_LIGHT_RADIUS);
    assert_eq!(radius(1.0), GATE_LIGHT_RADIUS);
}
