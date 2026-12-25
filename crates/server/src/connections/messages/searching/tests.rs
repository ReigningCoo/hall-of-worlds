use shared::ability::Ability;
use shared::dungeon::{Cell, Level};
use shared::energy::{SNEAK_TICKS_PER_CELL, level_move_energy};
use shared::movement::{Gait, LevelWay};
use shared::protocol::{ClientMessage, ServerMessage};
use shared::spot::{FINE, Spot};

use super::super::training::Walked;
use crate::connections::tests::TestClient;

#[test]
fn search_turns_sneak_off_and_the_other_way() {
    let mut test = TestClient::new();
    while test.end.receive().unwrap().is_some() {}
    assert!(test.client.toggle_sneak());
    assert!(test.client.toggle_search());
    assert!(test.client.searching() && !test.client.sneaking());
    let told: Vec<_> = std::iter::from_fn(|| test.end.receive().unwrap()).collect();
    assert_eq!(
        told,
        [
            ServerMessage::Sneaking(None, true),
            ServerMessage::Sneaking(None, false),
            ServerMessage::Searching(true)
        ]
    );
    assert!(test.client.toggle_sneak());
    assert!(test.client.sneaking() && !test.client.searching());
    assert!(test.client.toggle_sneak());
    assert!(!test.client.sneaking() && !test.client.searching());
}

#[test]
fn search_is_asked_for_as_a_toggle_everyone_knows() {
    let mut test = TestClient::new();
    let known = shared::ability::known(test.client.inventory.creature, &test.client.sheet);
    assert!(known.contains(&Ability::Search));
    let answers = test.send(&[ClientMessage::UseAbility {
        ability: Ability::Search,
        target: None,
    }]);
    assert!(answers.contains(&ServerMessage::Searching(true)));
    assert!(test.client.searching());
}

#[test]
fn searching_walks_at_sneaks_pace_on_a_level() {
    let mut test = TestClient::new();
    let mut level = Level::new(0, 0, 4, 1);
    for x in 0..4 {
        level.set(x, 0, Cell::Floor);
    }
    let way = LevelWay {
        level: &level,
        relief: None,
        terrain: None,
        gait: Gait::of(&test.client.sheet.skills),
    };
    let walked = Walked::of(
        &way,
        Spot::middle_of((1, 0)),
        Spot::middle_of((2, 0)),
        false,
    );
    let (_, walking) = test.client.level_move(&test.world, walked, true);
    assert_eq!(walking, level_move_energy(240 * FINE));
    test.client.toggle_search();
    let (_, searching) = test.client.level_move(&test.world, walked, true);
    assert_eq!(searching, test.client.speed * SNEAK_TICKS_PER_CELL);
}

#[test]
fn searching_steps_on_the_world_map_take_twice_as_long() {
    let mut test = TestClient::new();
    let ends = (Some(8), Some(8));
    let (from, to) = ((0, 400), (1, 400));
    let sheet = test.client.sheet.clone();
    let (_, walking) = test.client.world_step(&mut test.world, (from, to), ends);
    // The step practised Running, which would make the next one quicker.
    test.client.sheet = sheet;
    test.client.toggle_search();
    let (_, searching) = test.client.world_step(&mut test.world, (from, to), ends);
    assert_eq!(searching, 2 * walking);
}
