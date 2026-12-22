//! Noises players hear but can't see made (`heard.rs`): told out of sight,
//! not in sight, heard by a companion alone, never one's own.

use shared::companion::{CompanionKind, Stance};
use shared::creature::CreatureKind;
use shared::facing::Heading;
use shared::noise::{Noise, Source};
use shared::protocol::ServerMessage;
use shared::sound::{SoundClass, SoundNews};
use shared::spot::{CELL_SPAN, Spot};

use super::companion::Tie;
use super::noise::Made;
use super::tests::{beside_a_mob, player, run};
use crate::connections::tests::TestClient;

/// The `Sound`s sent since last asked.
fn heard(test: &mut TestClient) -> Vec<SoundNews> {
    let mut heard = Vec::new();
    while let Some(message) = test.end.receive().unwrap() {
        if let ServerMessage::Sound(news) = message {
            heard.push(news);
        }
    }
    heard
}

/// A player on Hard with room four cells east and a still dwarf at the end
/// of it, facing `heading`; the place, and the spot `cells` east of the player.
fn facing(
    heading: Heading,
) -> (
    TestClient,
    (crate::storage::SiteId, u32),
    impl Fn(i64) -> Spot,
) {
    let mut test = beside_a_mob(CreatureKind::Dwarf, 4);
    test.world.populations.0.values_mut().next().unwrap().mobs[0].still = true;
    // On Hard the player sees only ahead (all round on Normal).
    test.client.difficulty = Some(shared::difficulty::Difficulty::Hard);
    test.client.heading = heading;
    let place = *test.world.populations.0.keys().next().unwrap();
    let at = player(&test);
    heard(&mut test);
    (test, place, move |cells| {
        Spot::middle_of((at.0 + cells, at.1))
    })
}

#[test]
fn a_door_heard_out_of_sight_is_told_as_loud_as_heard() {
    let (mut test, place, east) = facing(Heading::WEST);
    super::make_noise(&mut test.world, place, Source::Door, east(2));
    run(&mut test, 1);
    let told = heard(&mut test);
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0].class, SoundClass::Door);
    assert_eq!(told[0].at, east(2));
    assert!(told[0].loudness > 0 && told[0].loudness < 1000);
}

#[test]
fn a_door_in_sight_is_not_told() {
    let (mut test, place, east) = facing(Heading::EAST);
    super::make_noise(&mut test.world, place, Source::Door, east(2));
    run(&mut test, 1);
    assert!(heard(&mut test).is_empty());
}

#[test]
fn a_sound_only_a_companion_hears_is_told() {
    let (mut test, place, east) = facing(Heading::WEST);
    // Carrying 2 cells: 3 cells off the player hears nothing.
    assert!(super::heard::make_sound(
        &mut test.world,
        place,
        "heard.bell",
        east(3),
        2
    ));
    run(&mut test, 1);
    assert!(heard(&mut test).is_empty());
    // Their dog, a cell from it, does.
    let owner = test.client.entity_id();
    let dog = &mut test.world.populations.0.values_mut().next().unwrap().mobs[0];
    dog.companion = Some(Tie::new(
        owner,
        CompanionKind::Pet,
        "Rex".into(),
        Stance::Follow,
    ));
    assert!(super::heard::make_sound(
        &mut test.world,
        place,
        "heard.bell",
        east(3),
        2
    ));
    run(&mut test, 1);
    let told = heard(&mut test);
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0].class, SoundClass::Key("heard.bell".into()));
    assert_eq!(told[0].loudness, 500);
}

#[test]
fn the_players_own_noises_are_never_told() {
    let (mut test, _, east) = facing(Heading::WEST);
    let me = test.client.entity_id();
    let population = test.world.populations.0.values_mut().next().unwrap();
    population.noises.push(Made {
        noise: Noise {
            loudness: 8 * CELL_SPAN as u32,
            ..Noise::new(Source::Footsteps, east(2))
        },
        by: Some(me),
        sneaker: None,
    });
    run(&mut test, 1);
    assert!(heard(&mut test).is_empty());
}
