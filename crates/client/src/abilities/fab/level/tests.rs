use shared::dungeon::{Cell, Level};

use super::*;
use crate::common::{FabCategory, FabTarget, FabThing};

fn ground(categories: &[FabCategory]) -> FabTarget {
    let mut target = FabTarget::new(FabThing::Ground, "Grass", Vec2::ZERO);
    for &category in categories {
        target.categories.add(category);
    }
    target.cell = Some((0, 0));
    target
}

#[test]
fn offers_suit_what_the_thing_is() {
    let mut level = Level::new(0, 0, 2, 1);
    level.set(0, 0, Cell::Ground);
    let plain = ground(&[FabCategory::Walkable, FabCategory::Trappable]);
    assert!(suits("level.search", &plain, &level));
    assert!(suits("level.campfire", &plain, &level));
    assert!(!suits("level.fell", &plain, &level));
    assert!(!suits("level.water", &plain, &level));
    let fire = ground(&[FabCategory::Walkable, FabCategory::Fire]);
    assert!(suits("level.feed", &fire, &level));
    assert!(!suits("level.campfire", &fire, &level));
}

#[test]
fn search_says_when_it_stops() {
    assert_eq!(label("level.search", Ability::Search, false), "Search");
    assert_eq!(
        label("level.search", Ability::Search, true),
        "Stop Searching"
    );
    assert_eq!(label("level.feed", Ability::MakeCampfire, false), "Feed");
}
