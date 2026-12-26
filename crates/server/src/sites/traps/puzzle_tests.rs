use shared::item::Quality;
use shared::poi::PoiKind;
use shared::protocol::ClientMessage;
use shared::trap::{
    ByHand, DenizenWay, Device, Look, PartAt, PartKind, PartState, Puzzle, PuzzlePart, Safe,
    Safety, SafetyKind, SetTrap, Setter, TrapAsk, TrapPiece,
};

use super::dev::DevTrap;
use super::parts::flip_at;
use super::play_tests::{cave, cell, place, set, snare, snared, trap};
use super::{TrapNow, TrapPlace, keep_known_traps};
use crate::connections::tests::TestClient;
use crate::ids::new_id;

fn stone(level: u32, (x, y): (i64, i64), wanted: PartState, now: PartState) -> PuzzlePart {
    PuzzlePart {
        kind: PartKind::FloorStone,
        at: PartAt {
            level,
            cell: (x as i32, y as i32),
            wall: None,
        },
        wanted,
        now,
        clue_seed: 0,
    }
}

/// `trap` made a puzzle trap of `parts`.
fn puzzled(mut trap: SetTrap, parts: Vec<PuzzlePart>, trapped: bool) -> SetTrap {
    trap.safety = Some(Safety::new(SafetyKind::Puzzle, trap.at.cell()));
    trap.safe = Safe::Armed;
    trap.puzzle = Puzzle::new(parts, trapped);
    trap
}

fn flip(test: &mut TestClient, (x, y): (i64, i64)) {
    let at = (x as i32, y as i32);
    let by = ByHand::Flip;
    test.send(&[ClientMessage::Trap(TrapAsk::Work { at, by })]);
}

fn tell(test: &mut TestClient) -> (Vec<shared::trap::KnownTrap>, Vec<shared::trap::KnownPart>) {
    keep_known_traps(std::slice::from_mut(&mut test.client), &mut test.world);
    let told = test.client.ground_told.traps.clone().unwrap();
    (told.1, told.2)
}

#[test]
fn every_part_right_makes_the_trap_safe_and_a_wrong_one_arms_it() {
    let mut cave = cave();
    let index = place(&cave.test).index;
    let (on, off) = (PartState::On, PartState::Off);
    let parts = vec![
        stone(index, cave.from, on, off),
        stone(index, cave.to, off, on),
    ];
    let snare = puzzled(snare(cave.to, Setter::Site), parts, false);
    let id = snare.id;
    set(&mut cave.test, snare);
    flip(&mut cave.test, cave.from);
    assert_eq!(trap(&mut cave.test, id).safe, Safe::Armed);
    flip(&mut cave.test, cave.to);
    let solved = trap(&mut cave.test, id);
    assert_eq!(solved.safe, Safe::Held);
    assert!(solved.puzzle.unwrap().is_solved());
    cave.test.steps(&[cave.step]);
    assert!(!snared(&cave.test), "a solved puzzle's trap is safe");
    flip(&mut cave.test, cave.to);
    assert_eq!(trap(&mut cave.test, id).safe, Safe::Armed);
}

#[test]
fn a_trapped_puzzles_wrong_flip_sets_its_trap_off() {
    let mut cave = cave();
    let index = place(&cave.test).index;
    let (on, off) = (PartState::On, PartState::Off);
    let parts = vec![
        stone(index, cave.to, on, on),
        stone(index, (cave.to.0 + 3, cave.to.1), on, off),
    ];
    let snare = puzzled(snare(cave.from, Setter::Site), parts, true);
    let id = snare.id;
    set(&mut cave.test, snare);
    flip(&mut cave.test, cave.to);
    assert!(
        snared(&cave.test),
        "it went off on its cell, where they stand"
    );
    assert!(trap(&mut cave.test, id).spent);
}

#[test]
fn a_part_too_far_off_is_not_flipped() {
    let mut cave = cave();
    let index = place(&cave.test).index;
    let far = (cave.from.0 + 3, cave.from.1);
    let parts = vec![
        stone(index, far, PartState::On, PartState::Off),
        stone(index, cave.to, PartState::On, PartState::Off),
    ];
    let snare = puzzled(snare(cave.to, Setter::Site), parts, false);
    let id = snare.id;
    set(&mut cave.test, snare);
    flip(&mut cave.test, far);
    let puzzle = trap(&mut cave.test, id).puzzle.unwrap();
    assert_eq!(puzzle.parts[0].now, PartState::Off);
}

#[test]
fn parts_seen_are_told_and_their_trap_once_detected() {
    let mut cave = cave();
    let place = place(&cave.test);
    let (on, off) = (PartState::On, PartState::Off);
    let parts = vec![
        stone(place.index, cave.from, on, off),
        stone(place.index, cave.to, on, off),
    ];
    let far = (cave.from.0 + 40, cave.from.1 + 40);
    let snare = puzzled(snare(far, Setter::Site), parts, false);
    set(&mut cave.test, snare.clone());
    let (traps, parts) = tell(&mut cave.test);
    assert!(traps.is_empty());
    assert_eq!(parts.len(), 2);
    assert!(parts.iter().all(|p| p.trap.is_none() && p.now == off));
    cave.test.client.detect_trap(place, &snare);
    let (_, parts) = tell(&mut cave.test);
    assert!(parts.iter().all(|p| p.trap == Some(snare.id)));
}

#[test]
fn detect_traps_near_a_part_finds_its_trap_far_off() {
    let mut cave = cave();
    let place = place(&cave.test);
    let parts = vec![
        stone(place.index, cave.from, PartState::On, PartState::Off),
        stone(place.index, cave.to, PartState::On, PartState::Off),
    ];
    let far = (cave.from.0 + 40, cave.from.1 + 40);
    let snare = puzzled(snare(far, Setter::Site), parts, false);
    set(&mut cave.test, snare.clone());
    let world = &mut cave.test.world;
    let found = (0..5000).any(|second| {
        let look = (second, 0);
        (cave.test.client).look_for_traps(world, look, Look::Detecting, (60, 60))
    });
    assert!(found, "never found from its parts");
    assert!(cave.test.client.knows_all_of(place, &snare));
}

#[test]
fn denizens_keep_off_puzzle_traps() {
    let piece = TrapPiece::Device(Device::Pit { spikes: false });
    let pit = SetTrap::new(new_id(), piece, cell((0, 0)), Quality::Common, Setter::Site);
    let parts = vec![
        stone(0, (3, 0), PartState::On, PartState::Off),
        stone(0, (6, 0), PartState::On, PartState::Off),
    ];
    let pit = puzzled(pit, parts, false);
    assert_eq!(pit.denizen_way(|_| true), DenizenWay::Avoids);
}

#[test]
fn a_dev_puzzle_has_its_parts_near_and_known() {
    let mut cave = cave();
    let order = DevTrap {
        piece: TrapPiece::Device(Device::Snare),
        at: cave.to,
        identified: true,
        seen: false,
        safety: None,
    };
    let (trap, place) = super::dev_puzzle::put_dev_puzzle(
        &mut cave.test.client,
        &mut cave.test.world,
        (order, 3, false),
    )
    .unwrap();
    let puzzle = trap.puzzle.clone().unwrap();
    assert_eq!(puzzle.parts.len(), 3);
    assert!(puzzle.right_count() == 0 && !puzzle.trapped);
    assert!(cave.test.client.knows_all_of(place, &trap));
    let (traps, _) = tell(&mut cave.test);
    assert_eq!(traps[0].safety.unwrap().parts, 3);
}

/// Every floor of `kind`'s site at `seed`, entered by its first.
fn floors(kind: PoiKind, seed: u64) -> (TestClient, TrapPlace) {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevEnterSite {
        kind,
        seed,
        level: 0,
        ruin: 0,
    }]);
    let place = place(&test);
    (test, place)
}

#[test]
fn built_sites_get_every_floors_traps_at_once_and_some_puzzles() {
    let (mut puzzles, mut checked) = (0, 0);
    for kind in [PoiKind::Castle, PoiKind::Crypt, PoiKind::StoneTower] {
        for seed in 1..8 {
            let (mut test, place) = floors(kind, seed);
            let visit = test.client.visit.as_ref().unwrap();
            let count = visit.site().unwrap().levels();
            if count < 2 {
                continue;
            }
            checked += 1;
            let levels = &test.world.site(place.site).levels;
            for index in 0..count {
                let traps = levels.get(&index).and_then(|l| l.traps.as_ref());
                assert!(traps.is_some(), "{kind:?} {seed}: floor {index} not placed");
                for trap in traps.unwrap().iter().filter(|t| t.puzzle.is_some()) {
                    puzzles += 1;
                    for part in &trap.puzzle.as_ref().unwrap().parts {
                        assert!(part.at.level < count);
                    }
                }
            }
        }
    }
    assert!(checked > 0, "no site had more than one floor");
    assert!(puzzles > 0, "no puzzle in {checked} sites");
}

#[test]
fn show_puzzle_parts_tells_parts_unseen_and_their_trap() {
    let mut cave = cave();
    let place = place(&cave.test);
    let (on, off) = (PartState::On, PartState::Off);
    let far = (cave.from.0 + 40, cave.from.1 + 40);
    let parts = vec![
        stone(place.index, far, on, off),
        stone(place.index, (far.0 + 1, far.1), on, off),
    ];
    let snare = puzzled(snare(cave.to, Setter::Site), parts, false);
    set(&mut cave.test, snare.clone());
    let (_, parts) = tell(&mut cave.test);
    assert!(parts.is_empty(), "parts out of sight and unremembered");
    let ask = shared::protocol::DevTraps::ShowParts;
    cave.test.send(&[ClientMessage::DevTraps(ask)]);
    let (traps, parts) = tell(&mut cave.test);
    assert_eq!(parts.len(), 2);
    assert!(parts.iter().all(|p| p.trap == Some(snare.id)));
    let known = traps.iter().find(|t| t.id == snare.id).unwrap();
    assert_eq!(known.safety.unwrap().parts, 2);
}

#[test]
fn a_puzzle_is_a_deed_only_the_first_time_it_is_solved() {
    let mut cave = cave();
    let here = place(&cave.test);
    let (on, off) = (PartState::On, PartState::Off);
    let parts = vec![
        stone(here.index, cave.from, on, off),
        stone(here.index, cave.to, on, on),
    ];
    let snare = puzzled(snare(cave.to, Setter::Site), parts, false);
    let id = snare.id;
    set(&mut cave.test, snare);
    let at = (here, (cave.from.0 as i32, cave.from.1 as i32));
    let mut flipped = || {
        let world = &mut cave.test.world;
        let now = TrapNow::of(world);
        let clients = std::slice::from_mut(&mut cave.test.client);
        flip_at(world, clients, at, now)
    };
    assert_eq!(flipped(), (true, true));
    assert_eq!(flipped(), (true, false));
    assert_eq!(flipped(), (true, false));
    // It makes the trap safe each time all the same.
    assert_eq!(trap(&mut cave.test, id).safe, Safe::Held);
}
