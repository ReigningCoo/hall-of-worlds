use super::*;
use crate::dungeon::{Cell, Level, Sight, line_is_clear};
use crate::noise::{WALL_PER_MILLE, muffled};
use crate::spot::Spot;

/// An open field of outside ground, 21 cells east–west, 3 north–south,
/// round `(0, 0)`.
fn field() -> Level {
    let mut level = Level::new(-10, -1, 21, 3);
    for y in -1..=1 {
        for x in -10..=10 {
            level.set(x, y, Cell::Ground);
        }
    }
    level
}

#[test]
fn a_cells_fog_is_the_larger_of_outdoor_and_spell_fog() {
    let mut level = field();
    level.set(1, 0, Cell::Floor);
    level.set_outdoor_fog(40);
    assert_eq!(level.fog_at(0, 0), 40, "outside");
    assert_eq!(level.fog_at(1, 0), 0, "indoors: no weather fog");
    level.set_spell_fog(1, 0, STEAM);
    level.set_spell_fog(0, 0, 20);
    assert_eq!(level.fog_at(1, 0), STEAM);
    assert_eq!(level.fog_at(0, 0), 40, "the thicker counts");
    level.set_spell_fog(0, 0, 0);
    assert_eq!(level.spell_fog().count(), 1, "0 clears it");
}

#[test]
fn steam_blocks_behind_one_cell_as_before() {
    let mut level = field();
    level.set_spell_fog(3, 0, STEAM);
    assert!(!line_is_clear(&level, (0, 0), (6, 0)), "behind it");
    assert!(!line_is_clear(&level, (0, 0), (6, 1)), "slanting behind it");
    assert!(line_is_clear(&level, (0, 0), (3, 0)), "the steam itself");
    assert!(line_is_clear(&level, (0, -1), (6, -1)), "the next row");
}

#[test]
fn mist_thins_sight_over_a_few_cells() {
    let mut level = field();
    level.set_outdoor_fog(40);
    // 40 a cell crossed: six cells between still see (240), seven don't.
    assert!(line_is_clear(&level, (0, 0), (7, 0)));
    assert!(!line_is_clear(&level, (0, 0), (8, 0)));
    let mut sight = Sight::new(&level);
    sight.add_view(&level, 0, 0, None);
    assert!(sight.is_seen(-7, 0) && sight.is_seen(7, 0));
    assert!(!sight.is_seen(-8, 0) && !sight.is_seen(10, 0));
}

#[test]
fn light_ignores_fog() {
    let mut level = field();
    level.set_outdoor_fog(200);
    level.set_spell_fog(3, 0, STEAM);
    let mut lit = Sight::new(&level);
    lit.add_light(&level, 0, 0, None);
    assert!(lit.is_seen(10, 0) && lit.is_seen(-10, 0));
    let mut seen = Sight::new(&level);
    seen.add_view(&level, 0, 0, None);
    assert!(!seen.is_seen(10, 0));
}

#[test]
fn muffling_a_full_fog_is_about_a_wall() {
    assert_eq!(muffle(900, 0), 900);
    assert_eq!(muffle(900, OPAQUE), 900 * FULL_FOG_PER_MILLE / 1000);
    assert_eq!(muffle(900, 2 * OPAQUE), 900 * 333 / 1000 * 333 / 1000);
    let half = muffle(900, OPAQUE / 2);
    assert!(half < 900 && half > 900 * FULL_FOG_PER_MILLE / 1000);
    assert_eq!(FULL_FOG_PER_MILLE, u64::from(WALL_PER_MILLE));
}

#[test]
fn fog_muffles_noise() {
    let mut level = field();
    let (from, to) = (Spot::middle_of((-5, 0)), Spot::middle_of((5, 0)));
    let clear = muffled(&level, from, to, 2400);
    assert_eq!(clear, 2400);
    level.set_spell_fog(0, 0, STEAM);
    assert_eq!(
        muffled(&level, from, to, 2400),
        2400 * WALL_PER_MILLE / 1000,
        "one cell of steam about one wall"
    );
    level.set_spell_fog(0, 0, 0);
    level.set_outdoor_fog(20);
    let misty = muffled(&level, from, to, 2400);
    assert!(misty < clear && misty > 2400 * WALL_PER_MILLE / 1000);
}
