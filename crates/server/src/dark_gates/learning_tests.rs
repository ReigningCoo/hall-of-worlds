//! What a relit gate gives of every rune in its address, and runes from saves
//! made before each was a skill.

use shared::dark_gate::{PlanetGates, RECOVERY_TICKS, RESPITE_TICKS};
use shared::hall::GateAddress;
use shared::protocol::{ClientMessage, DevGates, GateNews, ServerMessage};
use shared::rune::skill_of;
use shared::world::WorldSeed;

use crate::ServerWorld;
use crate::connections::tests::TestClient;
use crate::storage::Storage;
use crate::storage::tests::TestFolder;

/// Relights the planet's dark gate and crosses back through it: the runes of
/// its address, and what was answered.
fn relight_and_cross(test: &mut TestClient) -> ([u8; 7], Vec<ServerMessage>) {
    let planet = GateAddress::for_world(WorldSeed::new(1), 0).unwrap().seed();
    let PlanetGates::Dark(entrance) = test.world.dark_gates.on_planet(planet) else {
        panic!("one is dark");
    };
    // Out of the Hall first, or it is the nearest gate there that is relit.
    test.client.character.hall = None;
    test.send(&[ClientMessage::DevGates(DevGates::Relight)]);
    test.client.character.world_position = test.world.gate_position(entrance).unwrap();
    let answers = test.send(&[ClientMessage::EnterGate { entrance }]);
    let address = GateAddress::for_world(WorldSeed::new(1), entrance).unwrap();
    (address.place().code().0, answers)
}

fn percent(test: &TestClient, rune: u8) -> u32 {
    test.client.sheet.skills.percent(skill_of(rune).unwrap())
}

#[test]
fn a_relit_gate_gives_its_other_runes_points_once() {
    let mut test = TestClient::new();
    let (runes, answers) = relight_and_cross(&mut test);
    let expected = |rune| if rune == runes[0] { 50 } else { 5 };
    for rune in runes {
        assert_eq!(percent(&test, rune), expected(rune));
    }
    let told = |message: &ServerMessage| match message {
        ServerMessage::Sheet(sheet) => sheet.skills == test.client.sheet.skills,
        _ => false,
    };
    assert!(answers.iter().any(told), "the client has its new skills");
    // Not relit again, it gives nothing more.
    cross_again(&mut test);
    for rune in runes {
        assert_eq!(percent(&test, rune), expected(rune));
    }
}

/// Crosses back through the gate that is recovering.
fn cross_again(test: &mut TestClient) {
    let planet = GateAddress::for_world(WorldSeed::new(1), 0).unwrap().seed();
    let PlanetGates::Recovering { entrance, .. } = test.world.dark_gates.on_planet(planet) else {
        panic!("one is recovering");
    };
    test.client.character.hall = None;
    test.client.character.world_position = test.world.gate_position(entrance).unwrap();
    test.send(&[ClientMessage::EnterGate { entrance }]);
}

#[test]
fn a_gate_whose_runes_are_all_known_still_gives_points() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevGates(DevGates::Runes(true))]);
    let (runes, answers) = relight_and_cross(&mut test);
    for rune in runes {
        assert_eq!(percent(&test, rune), 55);
    }
    let taught = |message: &ServerMessage| {
        matches!(
            message,
            ServerMessage::Gates(GateNews::Own {
                learnt: Some(_),
                ..
            })
        )
    };
    assert!(!answers.iter().any(taught));
    // Only gates that may still teach are kept.
    test.client.endgame.saved.learnt.insert(12_345, 0);
    test.world
        .dark_gates
        .skip((RECOVERY_TICKS + RESPITE_TICKS) as u32);
    relight_and_cross(&mut test);
    assert_eq!(test.client.endgame.saved.learnt.len(), 1);
}

#[test]
fn an_old_save_keeps_its_runes() {
    let folder = TestFolder::new();
    let open = || {
        let storage = Storage::in_folder(&folder.0, WorldSeed::new(1).id());
        ServerWorld::open(WorldSeed::new(1), storage).unwrap()
    };
    let mut test = TestClient::of(open());
    test.send(&[ClientMessage::DevGates(DevGates::Won(true))]);
    drop(test.leave());
    // As saves were: runes 0 and 2, a bit each.
    let characters = std::fs::read_dir(folder.0.join("characters")).unwrap();
    let file = characters.map(|file| file.unwrap().path()).next().unwrap();
    let saved = std::fs::read_to_string(&file).unwrap();
    assert!(!saved.contains("runes"), "written as skills now");
    let old = saved.replacen("won: true", "won: true, runes: (5)", 1);
    let old = old.replacen("won:true", "won:true,runes:(5)", 1);
    assert_ne!(old, saved);
    std::fs::write(&file, old).unwrap();
    for _ in 0..2 {
        // The second time, from the save as it is written now.
        let test = TestClient::of(open());
        let known: Vec<u8> = test.client.known_runes().iter().collect();
        assert_eq!(known, [0, 2]);
        assert_eq!((percent(&test, 0), percent(&test, 1)), (50, 0));
        assert!(test.client.endgame.saved.won);
        drop(test.leave());
    }
    assert!(!std::fs::read_to_string(&file).unwrap().contains("runes: ("));
}
