use super::*;

#[test]
fn an_ooze_sinks_and_spreads_as_it_dies() {
    assert_eq!(sagged(0.0), Vec3::ONE);
    let (half, dead) = (sagged(0.5), sagged(1.0));
    assert!(half.y < 1.0 && dead.y < half.y && dead.y > 0.2);
    assert!(dead.x > half.x && half.x > 1.0);
    assert_eq!(dead.x, dead.z);
}

#[test]
fn a_body_is_left_alone_once_it_lies_still() {
    let mut world = World::new();
    let [first, second] = [(); 2].map(|()| world.spawn_empty().id());
    // Still falling: posed each frame, though its model hasn't changed.
    assert!(!lies_still(Some(&LiesStill(first)), Some(first), 0.9));
    assert!(!lies_still(None, Some(first), 1.0));
    assert!(lies_still(Some(&LiesStill(first)), Some(first), 1.0));
    // A new model has joints of its own, at rest.
    assert!(!lies_still(Some(&LiesStill(first)), Some(second), 1.0));
}
