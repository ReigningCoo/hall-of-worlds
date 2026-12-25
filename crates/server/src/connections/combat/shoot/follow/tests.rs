use shared::protocol::ClientMessage;
use shared::ranged::Design;

use super::super::tests::{arm, run, shoot};
use crate::connections::tests::TestClient;
use crate::entities::keep_wild_areas;

/// An arrow loosed in the wilderness flies on when the live area it is over
/// becomes another.
#[test]
fn a_shot_flies_on_as_areas_change() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::Down]);
    keep_wild_areas(std::slice::from_mut(&mut test.client), &mut test.world);
    arm(&mut test, Design::Longbow);
    test.time_passes = false;
    test.send(&[shoot(None)]);
    let loosed = (0..2_000).any(|_| {
        run(&mut test, 1);
        !test.client.shooting.flying.is_empty()
    });
    assert!(loosed);
    let place = |test: &TestClient| test.client.shooting.flying[0].place;
    let now = |test: &TestClient| test.client.visit.as_ref().unwrap().population();
    let before = now(&test);
    assert_eq!(place(&test), before);
    test.client.visit.as_mut().unwrap().set_wild_area(0);
    keep_wild_areas(std::slice::from_mut(&mut test.client), &mut test.world);
    assert_ne!(now(&test), before);
    assert_eq!(place(&test), now(&test));
}
