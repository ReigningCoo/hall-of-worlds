//! Dying anywhere ends in the character's own bed at The Way Inn.

use shared::creature::CreatureKind;
use shared::difficulty::Difficulty;
use shared::inn::{UPSTAIRS, own_bed_by, waking_cell};
use shared::poi::PoiKind;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::site::{DevArea, DevLayout, DevMobs};
use shared::spot::Spot;

use super::struck::killed as die;
use crate::connections::tests::TestClient;

/// Killed where they are, and what the client is told up to waking.
fn killed(test: &mut TestClient) -> Vec<ServerMessage> {
    while test.end.receive().unwrap().is_some() {}
    let tick = test.world.action_clock.ticks();
    die(&mut test.client, &mut test.world, tick);
    test.send(&[])
}

/// They are by their own bed, and were told of no other map on the way.
fn woke(test: &TestClient, told: &[ServerMessage]) {
    let visit = test.client.visit.as_ref().expect("in the inn");
    assert!(visit.id().is_inn() && visit.index() == UPSTAIRS);
    let cell = visit.position();
    assert_eq!(Some(cell), waking_cell(test.client.inn.tiers, &[]));
    assert!(own_bed_by(UPSTAIRS, cell).is_some());
    assert_eq!(test.client.character.hall, None);
    let deaths = (told.iter()).filter(|m| matches!(m, ServerMessage::Killed { .. }));
    assert_eq!(deaths.count(), 1);
    let maps: Vec<_> = (told.iter())
        .filter(|message| {
            matches!(
                message,
                ServerMessage::OnWorldMap { .. }
                    | ServerMessage::EnterHall { .. }
                    | ServerMessage::EnterLevel(_)
            )
        })
        .collect();
    assert!(
        matches!(maps[..], [ServerMessage::EnterLevel(_)]),
        "{maps:?}"
    );
}

fn into_a_castle(test: &mut TestClient) {
    test.send(&[ClientMessage::DevEnterSite {
        kind: PoiKind::Castle,
        seed: 7,
        level: 0,
        ruin: 0,
    }]);
}

#[test]
fn dying_anywhere_ends_in_their_own_bed() {
    let mut test = TestClient::new();
    let at = test.client.world_position();
    let told = killed(&mut test);
    woke(&test, &told);
    assert_eq!(test.client.world_position(), at, "from the world map");
    // In the inn itself, however often, with the same way out.
    let back = test.client.character.inn_return;
    assert!(back.is_some());
    let told = killed(&mut test);
    woke(&test, &told);
    assert_eq!(test.client.character.inn_return, back);
    assert_eq!(test.client.endgame.saved.deaths.count, 2);

    let mut test = TestClient::new();
    into_a_castle(&mut test);
    let told = killed(&mut test);
    woke(&test, &told);

    let mut test = TestClient::new();
    let middle = Spot::middle_of((0, 0));
    crate::sites::dev_wilderness(&mut test.client, &mut test.world, middle);
    assert!(test.client.visit.as_ref().unwrap().is_wilderness());
    let told = killed(&mut test);
    woke(&test, &told);
}

#[test]
fn dying_in_the_hall_steps_out_again_near_there() {
    let mut test = TestClient::new();
    let at = Spot::middle_of((1003, 2));
    crate::hall::enter(&mut test.client, &mut test.world, at);
    let told = killed(&mut test);
    woke(&test, &told);
    let (x, y) = test.client.character.inn_return.unwrap().cell();
    assert_eq!(y, 2);
    assert!((x - 1003).abs() <= shared::hall::GATE_SPACING);
    assert!(shared::hall::inn_way_behind(x, y).is_some());
}

#[test]
fn a_made_area_is_forgotten_and_not_gone_back_to() {
    let mut test = TestClient::new();
    into_a_castle(&mut test);
    let area = DevArea {
        size: 32,
        layout: DevLayout::Moat,
        mobs: DevMobs::Kind {
            kind: CreatureKind::Wolf,
            count: 0,
        },
        seed: 4,
    };
    test.send(&[ClientMessage::DevGenerateArea(area)]);
    let told = killed(&mut test);
    woke(&test, &told);
    assert!(test.client.character.dev_return.is_none());
}

#[test]
fn ironman_goes_nowhere_and_hears_nothing() {
    let mut test = TestClient::new();
    test.client.difficulty = Some(Difficulty::Ironman);
    into_a_castle(&mut test);
    let told = killed(&mut test);
    assert!(test.client.died_for_good && test.client.inn.moving.is_none());
    assert!(test.client.visit.is_none());
    assert_eq!(test.client.endgame.saved.deaths.count, 0);
    assert!(!(told.iter()).any(|message| matches!(
        message,
        ServerMessage::OnWorldMap { .. } | ServerMessage::EnterLevel(_)
    )));
}

#[test]
fn saved_before_they_are_moved_they_are_in_their_bed_already() {
    let mut test = TestClient::new();
    into_a_castle(&mut test);
    let tick = test.world.action_clock.ticks();
    die(&mut test.client, &mut test.world, tick);
    assert!(test.client.visit.is_none());
    let saved = test.client.waking_visit().expect("on the way to bed");
    assert!(saved.site.is_inn() && saved.level == UPSTAIRS);
    let cell = saved.position.cell();
    assert_eq!(Some(cell), waking_cell(test.client.inn.tiers, &[]));
    test.send(&[]);
    assert!(test.client.waking_visit().is_none());
}
