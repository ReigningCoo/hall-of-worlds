use shared::dungeon::{Cell, Level};

use super::*;

#[test]
fn the_ground_is_for_walking_water_and_fires() {
    let mut level = Level::new(0, 0, 4, 1);
    level.set(0, 0, Cell::Floor);
    level.set(1, 0, Cell::Water);
    level.set(2, 0, Cell::Wall);
    level.set(3, 0, Cell::Ground);
    level.set_campfire(3, 0, Some(2));
    let floor = ground_categories(&level, (0, 0));
    assert!(floor.has(C::Walkable) && floor.has(C::Trappable));
    assert!(!floor.has(C::Water) && !floor.has(C::Fire));
    let water = ground_categories(&level, (1, 0));
    assert!(water.has(C::Water) && !water.has(C::Trappable));
    assert!(!ground_categories(&level, (2, 0)).has(C::Trappable));
    assert!(ground_categories(&level, (3, 0)).has(C::Fire));
}

#[test]
fn the_first_part_found_is_kept_and_categories_add_up() {
    let mut found = Found::default();
    found.at((1, 2), FabPart::Gate, &[C::Way]);
    found.at((5, 5), FabPart::Stairs { up: true }, &[C::Pickable]);
    assert_eq!(found.cell, Some((1, 2)));
    assert_eq!(found.part, FabPart::Gate);
    assert!(found.categories.has(C::Way) && found.categories.has(C::Pickable));
}
