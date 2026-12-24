use super::*;

#[test]
fn an_ooze_sinks_and_spreads_as_it_dies() {
    assert_eq!(sagged(0.0), Vec3::ONE);
    let (half, dead) = (sagged(0.5), sagged(1.0));
    assert!(half.y < 1.0 && dead.y < half.y && dead.y > 0.2);
    assert!(dead.x > half.x && half.x > 1.0);
    assert_eq!(dead.x, dead.z);
}
