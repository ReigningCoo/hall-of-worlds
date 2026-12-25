use super::{COLUMN_WIDTH, Place, ROW_HEIGHT};
use crate::damage_numbers::look::{LIFE, offset};

/// Blows landing every `gap` seconds: no two numbers showing at once are ever
/// on each other.
fn check(blows: usize, gap: f32) {
    let mut placed: Vec<(Place, f32)> = Vec::new();
    for turn in 0..blows {
        let now = turn as f32 * gap;
        let showing: Vec<_> = (placed.iter())
            .map(|(place, born)| (*place, now - born))
            .filter(|(_, age)| *age < LIFE)
            .collect();
        placed.push((Place::free(&showing, turn), now));
    }
    for step in 0..200 {
        let now = step as f32 * 0.02;
        let at: Vec<_> = (placed.iter())
            .filter(|(_, born)| (*born..*born + LIFE).contains(&now))
            .map(|(place, born)| offset(now - born, *place))
            .collect();
        for (i, a) in at.iter().enumerate() {
            for b in &at[i + 1..] {
                let apart = (*a - *b).abs();
                assert!(
                    apart.x >= COLUMN_WIDTH - 7.0 || apart.y >= ROW_HEIGHT - 0.1,
                    "{a} and {b} at {now}, blows {gap} apart"
                );
            }
        }
    }
}

#[test]
fn numbers_over_one_creature_are_never_on_each_other() {
    check(12, 0.0);
    check(12, 0.05);
    check(20, 0.2);
    check(8, 0.5);
}

#[test]
fn a_lone_number_starts_at_the_top_and_changes_sides() {
    let (one, next) = (Place::free(&[], 0), Place::free(&[], 1));
    assert_eq!((one.down, next.down), (0.0, 0.0));
    assert_eq!(one.side(), -next.side());
}
