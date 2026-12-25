use super::*;
use crate::id::Id;
use crate::item::Quality;

fn part(n: i32, wanted: PartState, now: PartState) -> PuzzlePart {
    PuzzlePart {
        kind: PartKind::Lever,
        at: PartAt {
            level: 2,
            cell: (n, 1),
            wall: Some((n, 0)),
        },
        wanted,
        now,
        clue_seed: n as u64,
    }
}

fn puzzle_trap(trapped: bool) -> SetTrap {
    let mut trap = SetTrap::new(
        Id::for_test(1),
        TrapPiece::Device(Device::JawTrap),
        TrapAt::Cell { x: 5, y: 5 },
        Quality::Common,
        Setter::Site,
    );
    trap.safety = Some(Safety::new(SafetyKind::Puzzle, (5, 5)));
    let parts = vec![
        part(1, PartState::On, PartState::Off),
        part(2, PartState::Off, PartState::Off),
        part(3, PartState::On, PartState::Off),
    ];
    trap.puzzle = Puzzle::new(parts, trapped);
    trap
}

#[test]
fn only_two_or_three_parts() {
    let one = vec![part(1, PartState::On, PartState::Off)];
    assert!(Puzzle::new(one, false).is_none());
    let four = (1..=4)
        .map(|n| part(n, PartState::On, PartState::Off))
        .collect();
    assert!(Puzzle::new(four, false).is_none());
}

#[test]
fn safe_only_while_every_part_matches() {
    let mut trap = puzzle_trap(false);
    assert!(trap.is_ready(0));
    let first = trap.flip(0).unwrap();
    assert!(!first.solved && !first.set_off);
    assert!(trap.is_ready(0));
    let last = trap.flip(2).unwrap();
    assert!(last.solved);
    assert_eq!(last.now, PartState::On);
    assert!(!trap.is_ready(0));
    // Flipping a right part back arms it again.
    let back = trap.flip(1).unwrap();
    assert!(!back.solved && !back.set_off);
    assert!(trap.is_ready(0));
}

#[test]
fn only_the_first_solving_is_the_first() {
    let mut trap = puzzle_trap(false);
    assert!(!trap.flip(0).unwrap().first);
    assert!(trap.flip(2).unwrap().first);
    assert!(!trap.flip(1).unwrap().first);
    let again = trap.flip(1).unwrap();
    assert!(again.solved && !again.first);
    // One solved in an older save, which doesn't say so.
    trap.puzzle.as_mut().unwrap().solved_before = false;
    trap.flip(1).unwrap();
    assert!(!trap.flip(1).unwrap().first);
}

#[test]
fn older_saves_puzzles_load_as_never_solved() {
    let puzzle = puzzle_trap(true).puzzle.unwrap();
    let text = ron::to_string(&puzzle).unwrap();
    let older = text.replace(",solved_before:false", "");
    assert!(!older.contains("solved_before"));
    assert_eq!(ron::from_str::<Puzzle>(&older).unwrap(), puzzle);
}

#[test]
fn a_trapped_puzzle_goes_off_on_a_wrong_flip() {
    let mut trap = puzzle_trap(true);
    assert!(!trap.flip(0).unwrap().set_off);
    assert!(trap.flip(1).unwrap().set_off);
    assert!(!trap.flip(1).unwrap().set_off);
}

#[test]
fn flips_are_refused_off_a_puzzle() {
    let mut trap = puzzle_trap(false);
    assert_eq!(trap.flip(3), Err(WorkRefused::NoSuchPart));
    trap.safety = Some(Safety::new(SafetyKind::Lever, (5, 4)));
    assert_eq!(trap.flip(0), Err(WorkRefused::NotThatWay));
    let lever = Safety::new(SafetyKind::Lever, (0, 0));
    assert_eq!(
        Work::Flip(0).works(lever.kind),
        Err(WorkRefused::NotThatWay)
    );
    let puzzle = Safety::new(SafetyKind::Puzzle, (0, 0));
    assert_eq!(
        puzzle.work(Work::Flip(0), Safe::Armed, 0),
        Err(WorkRefused::ByParts)
    );
    assert_eq!(
        puzzle.work(Work::Pull, Safe::Armed, 0),
        Err(WorkRefused::NotThatWay)
    );
}

#[test]
fn parts_are_found_by_level_and_cell_or_wall() {
    let puzzle = puzzle_trap(false).puzzle.unwrap();
    assert_eq!(puzzle.part_at(2, (2, 1)), Some(1));
    assert_eq!(puzzle.part_at(2, (3, 0)), Some(2));
    assert_eq!(puzzle.part_at(1, (2, 1)), None);
    assert_eq!(puzzle.right_count(), 1);
}

#[test]
fn disarming_halves_for_each_part() {
    let trap = puzzle_trap(false);
    let mut plain = trap.clone();
    plain.puzzle = None;
    let whole = plain.disarm_chance(100, 50, 50);
    assert_eq!(trap.disarm_chance(100, 50, 50), whole / 8);
}

#[test]
fn older_saves_load_without_a_puzzle() {
    let mut trap = puzzle_trap(false);
    trap.puzzle = None;
    let text = ron::to_string(&trap).unwrap().replace(",puzzle:None", "");
    assert!(!text.contains("puzzle"));
    let loaded: SetTrap = ron::from_str(&text).unwrap();
    assert_eq!(loaded, trap);
    let safety = r#"(kind:Lever,at:(1,2))"#;
    let known: KnownSafety = ron::from_str(safety).unwrap();
    assert_eq!(known.parts, 0);
}
