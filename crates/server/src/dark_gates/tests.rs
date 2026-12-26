//! Crossing dark and recovering gates, runes, and the server's own saves of
//! them, through a client and its messages.

use shared::dark_gate::{GateState, PlanetGates, RECOVERY_TICKS, RESPITE_TICKS};
use shared::hall::GateAddress;
use shared::protocol::{BrokenGate, ClientMessage, DevGates, GateNews, ServerMessage};
use shared::rune::KnownRunes;
use shared::spot::Spot;
use shared::world::WorldSeed;

use super::GateStore;
use super::secret::random_seed;
use super::tell::broken_near;
use crate::clock::ActionClock;
use crate::connections::tests::TestClient;
use crate::storage::tests::TestFolder;
use crate::storage::{SecretSave, Storage};

fn gate(entrance: u8) -> GateAddress {
    GateAddress::for_world(WorldSeed::new(1), entrance).expect("one of the Hall's")
}

/// Which of the test world's gates is dark, and one that isn't.
fn dark_and_working(test: &TestClient) -> (u8, u8) {
    match test.world.dark_gates.on_planet(gate(0).seed()) {
        PlanetGates::Dark(entrance) => (entrance, (entrance + 1) % 8),
        gates => panic!("{gates:?}"),
    }
}

/// Puts the player at a World Gate on the world map and has them go through.
fn into_the_hall(test: &mut TestClient, entrance: u8) -> Vec<ServerMessage> {
    test.client.character.hall = None;
    test.client.character.world_position = test.world.gate_position(entrance).unwrap();
    test.send(&[ClientMessage::EnterGate { entrance }])
}

/// Puts the player before a gate in the Hall and has them step into it.
fn onto_the_planet(test: &mut TestClient, entrance: u8) -> Vec<ServerMessage> {
    let place = gate(entrance).place();
    let (x, y) = place.front();
    crate::hall::enter(&mut test.client, &mut test.world, Spot::middle_of((x, y)));
    test.steps(&[(0, place.y() - y)])
}

fn told_dark(answers: &[ServerMessage]) -> usize {
    let dark = ServerMessage::Gates(GateNews::Dark);
    answers.iter().filter(|&answer| *answer == dark).count()
}

fn learnt(answers: &[ServerMessage]) -> Option<u8> {
    answers.iter().find_map(|answer| match answer {
        ServerMessage::Gates(GateNews::Own { learnt, .. }) => *learnt,
        _ => None,
    })
}

/// Whether they went through: a gate's pair is told when it is new.
fn went_through(answers: &[ServerMessage]) -> bool {
    let mut told = answers.iter();
    told.any(|answer| matches!(answer, ServerMessage::VisitedGates(_)))
}

#[test]
fn a_dark_gate_refuses_from_its_planet() {
    let mut test = TestClient::new();
    let (dark, working) = dark_and_working(&test);
    let answers = into_the_hall(&mut test, dark);
    assert_eq!(told_dark(&answers), 1);
    assert!(!went_through(&answers));
    assert_eq!(test.client.character.hall, None);
    assert!(went_through(&into_the_hall(&mut test, working)));
    assert!(test.client.character.hall.is_some());
}

#[test]
fn a_dark_gate_in_the_hall_is_only_a_floor_to_stand_on() {
    let mut test = TestClient::new();
    let (dark, working) = dark_and_working(&test);
    let answers = onto_the_planet(&mut test, dark);
    assert_eq!(told_dark(&answers), 1);
    assert!(!went_through(&answers));
    let place = gate(dark).place();
    let at = test.client.character.hall.expect("still in the Hall");
    assert_eq!(at.cell(), (at.cell().0, place.y()));
    // Told once, however much they move about on it, and again on coming back.
    let here = crate::hall::as_sent(&test.client, at);
    assert_eq!(told_dark(&test.move_to(here.offset(10, 0))), 0);
    let away = if place.y() < 0 { 1 } else { -1 };
    assert_eq!(told_dark(&test.steps(&[(0, away), (0, -away)])), 1);
    // Relit while they stand there, it takes them on their next move.
    assert!(test.world.dark_gates.relight(gate(dark)));
    assert!(went_through(&test.move_to(here.offset(10, 0))));
    assert!(went_through(&onto_the_planet(&mut test, working)));
}

#[test]
fn crossing_back_through_a_recovering_gate_teaches_a_rune_once() {
    let mut test = TestClient::new();
    let (dark, working) = dark_and_working(&test);
    test.send(&[ClientMessage::DevGates(DevGates::Relight)]);
    let code = gate(dark).place().code();
    // Out of the Hall, and through another gate, nothing.
    assert_eq!(learnt(&onto_the_planet(&mut test, dark)), None);
    assert_eq!(learnt(&into_the_hall(&mut test, working)), None);
    assert_eq!(learnt(&into_the_hall(&mut test, dark)), Some(code.0[0]));
    assert!(test.client.known_runes().knows(code.0[0]));
    assert_eq!(learnt(&into_the_hall(&mut test, dark)), None);
    // Restored, it teaches nothing more, even to someone who knows none.
    test.client.endgame.saved = Default::default();
    test.client.sheet.skills = Default::default();
    test.world.dark_gates.skip(RECOVERY_TICKS as u32);
    assert_eq!(learnt(&into_the_hall(&mut test, dark)), None);
}

#[test]
fn a_later_relighting_teaches_another() {
    let mut test = TestClient::new();
    let mut known = 0;
    for _ in 0..3 {
        let (dark, _) = dark_and_working(&test);
        test.send(&[ClientMessage::DevGates(DevGates::Relight)]);
        assert!(learnt(&into_the_hall(&mut test, dark)).is_some());
        known += 1;
        assert_eq!(test.client.known_runes().iter().count(), known);
        test.world
            .dark_gates
            .skip((RECOVERY_TICKS + RESPITE_TICKS) as u32);
        test.client.character.hall = None;
    }
}

#[test]
fn someone_who_has_won_goes_through_but_learns_nothing_of_a_dark_gate() {
    let mut test = TestClient::new();
    let (dark, _) = dark_and_working(&test);
    test.send(&[ClientMessage::DevGates(DevGates::Won(true))]);
    let answers = into_the_hall(&mut test, dark);
    assert!(went_through(&answers));
    assert_eq!((told_dark(&answers), learnt(&answers)), (0, None));
    let answers = onto_the_planet(&mut test, dark);
    assert_eq!(told_dark(&answers), 0);
}

#[test]
fn only_broken_gates_near_the_player_are_told() {
    let mut test = TestClient::new();
    let (dark, working) = dark_and_working(&test);
    test.client.character.world_position = test.world.gate_position(dark).unwrap();
    let seen = BrokenGate {
        place: gate(dark).place().number(),
        state: GateState::Dark,
        open: false,
    };
    assert_eq!(broken_near(&test.client, &test.world), [seen]);
    // It looks as broken to someone who has won, but lets them through.
    test.client.endgame.saved.won = true;
    let open = BrokenGate { open: true, ..seen };
    assert_eq!(broken_near(&test.client, &test.world), [open]);
    test.client.character.world_position = test.world.gate_position(working).unwrap();
    assert_eq!(broken_near(&test.client, &test.world), []);
    // In the Hall, about one in 8 of the hundred gates near.
    onto_the_planet(&mut test, dark);
    test.client.endgame.saved.won = false;
    let near = broken_near(&test.client, &test.world);
    assert!(
        near.contains(&seen) && (4..30).contains(&near.len()),
        "{}",
        near.len()
    );
    test.enter_a_castle();
    assert_eq!(broken_near(&test.client, &test.world), []);
}

#[test]
fn nobody_new_arrives_at_a_dark_gate() {
    let test = TestClient::new();
    let (dark, _) = dark_and_working(&test);
    let dark = test.world.gate_position(dark).unwrap();
    for number in 0..100 {
        let id = shared::protocol::CharacterId(shared::id::Id::for_test(number));
        assert_ne!(crate::world_map::arrival(&test.world, &id), dark);
    }
}

fn load(folder: &TestFolder, ticks: u64) -> Result<GateStore, String> {
    let storage = Storage::in_folder(&folder.0, WorldSeed::new(1).id());
    GateStore::load(&storage, ActionClock::new(ticks))
}

/// Saves a secret like a real server's, which tests' own never is.
fn save_secret(folder: &TestFolder, seed: u64) {
    let storage = Storage::in_folder(&folder.0, WorldSeed::new(1).id());
    storage.save_secret(&SecretSave { seed });
}

#[test]
fn gates_stay_as_they_were_over_a_restart() {
    let folder = TestFolder::new();
    save_secret(&folder, 77);
    let store = load(&folder, 1000).unwrap();
    let PlanetGates::Dark(dark) = store.on_planet(gate(0).seed()) else {
        panic!("one is always dark at first");
    };
    assert!(store.relight(gate(dark)));
    assert!(!store.relight(gate(dark)), "it isn't dark now");
    store.skip(500);
    let before = store.state(gate(dark));
    assert!(matches!(before, GateState::Recovering { share: 1.. }));
    drop(store);
    let store = load(&folder, 1000).unwrap();
    assert_eq!(store.state(gate(dark)), before);
    // The next dark gate is the same too, going by the same secret.
    store.skip((RECOVERY_TICKS + RESPITE_TICKS) as u32);
    let next = store.on_planet(gate(0).seed());
    assert!(matches!(next, PlanetGates::Dark(entrance) if entrance != dark));
    drop(store);
    assert_eq!(load(&folder, 1000).unwrap().on_planet(gate(0).seed()), next);
}

#[test]
fn a_damaged_secret_stops_the_server_without_showing_it() {
    let folder = TestFolder::new();
    save_secret(&folder, 1_234_567);
    let file = folder.0.join("gate-secret.ron");
    let damaged = std::fs::read_to_string(&file)
        .unwrap()
        .replace("1234567", "\"1234567\"");
    std::fs::write(&file, &damaged).unwrap();
    let error = load(&folder, 0).err().expect("refused");
    assert!(
        error.contains("gate-secret.ron") && !error.contains("1234567"),
        "{error}"
    );
    // Left as it was, for its host to put right. Deleted, there is a new one.
    assert_eq!(std::fs::read_to_string(&file).unwrap(), damaged);
    std::fs::remove_file(&file).unwrap();
    drop(load(&folder, 0).unwrap());
    assert!(file.exists());
}

#[test]
fn damaged_relightings_are_put_aside() {
    let folder = TestFolder::new();
    let file = folder.0.join("gates.ron");
    std::fs::create_dir_all(&folder.0).unwrap();
    std::fs::write(&file, "nonsense").unwrap();
    let store = load(&folder, 0).unwrap();
    assert!(matches!(
        store.on_planet(gate(0).seed()),
        PlanetGates::Dark(_)
    ));
    assert!(folder.0.join("gates.ron.broken").exists());
}

#[test]
fn secrets_are_random_and_never_shown() {
    assert_ne!(random_seed(), random_seed());
    let save = SecretSave { seed: 1_234_567 };
    let saved = crate::saves::Save::Secret(save.clone());
    assert!(!format!("{save:?} {saved:?}").contains("1234567"));
}

#[test]
fn a_characters_runes_and_victory_are_kept() {
    let folder = TestFolder::new();
    let open = || {
        let storage = Storage::in_folder(&folder.0, WorldSeed::new(1).id());
        crate::ServerWorld::open(WorldSeed::new(1), storage).unwrap()
    };
    let mut test = TestClient::of(open());
    assert_eq!(test.client.known_runes(), KnownRunes::default());
    let (dark, _) = dark_and_working(&test);
    test.send(&[
        ClientMessage::DevGates(DevGates::Relight),
        ClientMessage::DevGates(DevGates::Won(true)),
    ]);
    let rune = learnt(&into_the_hall(&mut test, dark));
    let saved = test.client.endgame.saved.clone();
    let skills = test.client.sheet.skills.clone();
    drop(test.leave());
    let test = TestClient::of(open());
    assert_eq!(test.client.endgame.saved, saved);
    assert_eq!(test.client.sheet.skills, skills);
    let mut runes = KnownRunes::default();
    runes.learn(rune.unwrap());
    let told = GateNews::Own {
        runes,
        won: true,
        past: true,
        learnt: None,
    };
    assert!(test.welcome.contains(&ServerMessage::Gates(told)));
}
