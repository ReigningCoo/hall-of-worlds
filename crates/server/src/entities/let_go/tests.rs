//! Levels let go of, and what mobs no save keeps leave there.

use std::time::Duration;

use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Item, ItemKind};

use super::*;
use crate::entities::made::SPLIT_NUMBERS;
use crate::entities::tests::beside_a_mob;
use crate::entities::{Doing, lodge};

/// Whether the dagger lodged in a mob is on the ground once its level is let
/// go of, with the mob numbered `number` (its own if `None`), and whether a
/// record of the mob is left.
fn after(number: Option<u32>) -> (bool, bool) {
    let mut test = beside_a_mob(CreatureKind::Slime, 3);
    let place = *test.world.populations.0.keys().next().unwrap();
    let population = test.world.populations.0.get_mut(&place).unwrap();
    (population.mobs.iter_mut()).for_each(|mob| mob.doing = Doing::Idle);
    let mob = &mut population.mobs[0];
    mob.number = number.unwrap_or(mob.number);
    let id = mob.id;
    let dagger = Item::new(Id::for_test(90), ItemKind::Dagger);
    assert!(lodge(&mut test.world, place, id, dagger).is_none());
    let population = test.world.populations.0.get_mut(&place).unwrap();
    let long_ago = Instant::now().checked_sub(KEPT_FOR + Duration::from_secs(1));
    population.empty_since = Some(long_ago.expect("up for a minute"));
    let_go_of_levels(&mut test.world, &BTreeSet::new());
    assert!(!test.world.populations.0.contains_key(&place));
    let level = &test.world.site(place.0).levels[&place.1];
    let mut lying = level.ground.values().flatten();
    let lies = lying.any(|item| item.id == Id::for_test(90));
    (lies, level.records.contains_key(&id))
}

#[test]
fn one_no_save_keeps_leaves_what_it_carried() {
    assert_eq!(after(Some(SPLIT_NUMBERS)), (true, false));
}

#[test]
fn one_its_level_keeps_has_it_still() {
    assert_eq!(after(None), (false, true));
}
