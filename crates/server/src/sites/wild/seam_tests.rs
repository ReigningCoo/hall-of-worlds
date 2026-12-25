//! Across the planet's seam: a place just past it is beside the player, not a lap away.

use shared::spot::Spot;

use super::enter_wilderness;
use crate::connections::tests::TestClient;

#[test]
fn a_place_past_the_seam_is_counted_on_the_players_side() {
    let mut test = TestClient::new();
    let (_, y) = test.client.world_position();
    let y = test.world.wilderness.wild.centre_of(0, y).1;
    let width = test.world.wilderness.wild.width();
    let at = Spot::middle_of((2, y));
    assert!(enter_wilderness(&mut test.client, &mut test.world, at));
    let visit = test.client.visit.as_mut().expect("in the wilderness");
    let past = Spot::middle_of((width - 3, y));
    visit.move_for_test((2, y));
    assert_eq!(visit.near_side(past), Spot::middle_of((-3, y)));
    assert_eq!(visit.near_side(at), at);
    // And from the other side.
    visit.move_for_test((width - 3, y));
    assert_eq!(visit.near_side(at), Spot::middle_of((width + 2, y)));
    assert_eq!(visit.near_side(past), past);
}
