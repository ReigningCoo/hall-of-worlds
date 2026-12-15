use super::*;
use crate::creature::CreatureKind;
use crate::dungeon::Cell;
use crate::facing::{Field, Heading};
use crate::rng::Seed;
use crate::skill::Skills;

/// A room of floor 12 cells long and 5 deep, with a wall across x 6 from y 0
/// to 2, leaving a gap at y 3 and 4.
fn room() -> Level {
    let mut level = Level::new(0, 0, 12, 5);
    for x in 0..12 {
        for y in 0..5 {
            level.set(x, y, Cell::Floor);
        }
    }
    for y in 0..3 {
        level.set(6, y, Cell::Wall);
    }
    level
}

/// An eye in the middle of cell (`x`, `y`), looking east.
fn eye_at(x: i64, y: i64) -> Cone {
    let field = Field::of(CreatureKind::FloatingEye, 0);
    Cone::new(Spot::middle_of((x, y)), Heading::EAST, field)
}

#[test]
fn a_gaze_needs_its_field_of_view() {
    let level = room();
    let eye = eye_at(2, 3);
    // Ahead of it, in reach.
    assert!(can_gaze(&level, &eye, Spot::middle_of((5, 3))));
    // Behind it, past the near circle, in reach and in a clear line.
    assert!(!can_gaze(&level, &eye, Spot::middle_of((0, 3))));
    // Turned round, it does.
    let turned = Cone::new(eye.at, Heading::WEST, eye.field);
    assert!(can_gaze(&level, &turned, Spot::middle_of((0, 3))));
}

#[test]
fn a_gaze_needs_a_clear_line_and_reaches_only_so_far() {
    let level = room();
    let eye = eye_at(4, 1);
    // The wall at x 6 is between them.
    assert!(!can_gaze(&level, &eye, Spot::middle_of((8, 1))));
    // Through the gap it is clear.
    let low = eye_at(4, 4);
    assert!(can_gaze(&level, &low, Spot::middle_of((8, 4))));
    // Out of reach, though clear and ahead.
    let far = eye_at(0, 4);
    assert!(can_gaze(&level, &far, Spot::middle_of((6, 4))));
    assert!(!can_gaze(&level, &far, Spot::middle_of((7, 4))));
}

#[test]
fn the_mind_row_resists_a_gaze() {
    let eye = CreatureKind::FloatingEye.def().attributes;
    let power = gaze_power(&eye);
    let dull = gaze_resistance(&Attributes::all(40), None);
    let sharp = gaze_resistance(&Attributes::all(200), None);
    assert!(sharp > dull);
    // Only the Mind row counts: a strong body resists no better.
    let strong = Attributes {
        strength: 250,
        toughness: 250,
        agility: 250,
        ..Attributes::all(40)
    };
    assert_eq!(gaze_resistance(&strong, None), dull);
    // Warding helps.
    let mut warded = Skills::default();
    warded.set_percent(super::super::harm::warding_skill(), 100);
    assert!(gaze_resistance(&Attributes::all(40), Some(&warded)) > dull);
    // Over many rolls, a sharp mind is held far less often than a dull one.
    let held = |resistance| {
        let mut rng = Seed::new(7).rng();
        (0..2000)
            .filter(|_| gaze_holds(power, resistance, &mut rng))
            .count()
    };
    let (dull, sharp) = (held(dull), held(sharp));
    assert!(dull * 2 > sharp * 3, "{dull} against {sharp}");
    assert!(sharp > 0);
}

#[test]
fn a_gaze_holds_a_few_seconds_on_its_own_beat() {
    let held = gazed(100);
    assert_eq!(held.source, Source::Gazed);
    assert!(held.lasts(100));
    let ticks = GAZE_SECONDS * ACTION_TICKS_PER_SECOND as u64;
    assert!(held.lasts(100 + ticks - 1));
    assert!(!held.lasts(100 + ticks));
    // Once in every `GAZE_EVERY_SECONDS`, never twice in a row.
    let every = GAZE_EVERY_SECONDS * ACTION_TICKS_PER_SECOND as u64;
    let eye = Id::for_test(3);
    let due: Vec<u64> = (0..every * 3).filter(|&t| gaze_due(eye, t)).collect();
    assert_eq!(due.len(), 3);
    assert_eq!(due[1] - due[0], every);
    // Two eyes keep beats of their own.
    let other = Id::for_test(4);
    assert!((0..every).any(|t| gaze_due(eye, t) != gaze_due(other, t)));
}
