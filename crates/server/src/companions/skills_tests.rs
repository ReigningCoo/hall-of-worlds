//! Hirelings' skill sheets (companions' home plan PR 4): rolled once when
//! first made and saved, none for pets, practised by doing and saved again.

use shared::companion::CompanionKind;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::rng::Seed;
use shared::skill::SkillId;

use super::tests::{kept, mob, with_wolf};
use super::{Rolled, give};
use crate::connections::tests::TestClient;

/// A player in a castle with a hireling of theirs beside them.
fn with_hireling() -> (TestClient, Id) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(9));
    let given = (rolled, CompanionKind::Hireling, "Tom".to_owned());
    let id = give(&mut test.client, &test.world, given, None).expect("given");
    kept(&mut test);
    (test, id)
}

fn saved(test: &TestClient, id: Id) -> Option<shared::skill::Skills> {
    let kept = test.client.companions.kept.iter();
    kept.map(|kept| &kept.save)
        .find(|save| save.companion.id == id)
        .and_then(|save| save.skills.clone())
}

#[test]
fn a_hireling_rolls_a_sheet_once_and_keeps_it() {
    let (mut test, id) = with_hireling();
    let sheet = saved(&test, id).expect("a sheet");
    assert!(!sheet.is_empty());
    assert_eq!(mob(&test, id).unwrap().sheet(), Some(&sheet));
    kept(&mut test);
    assert_eq!(saved(&test, id), Some(sheet));
}

#[test]
fn a_pet_has_none() {
    let (test, id) = with_wolf();
    assert_eq!(saved(&test, id), None);
    assert!(mob(&test, id).unwrap().sheet().is_none());
}

#[test]
fn practice_is_saved_with_its_owner() {
    let (mut test, id) = with_hireling();
    let before = saved(&test, id).unwrap();
    let axe = SkillId::find("combat/melee/axe").unwrap();
    let (place, _) = test.world.escortee_at(id).unwrap();
    let tick = test.world.action_clock.ticks();
    test.world.practise_mob((place, id), [axe], (500, tick));
    // Once in 5 seconds: a second practice at once gives nothing more.
    test.world.practise_mob((place, id), [axe], (500, tick));
    kept(&mut test);
    let after = saved(&test, id).unwrap();
    assert_eq!(after.practice(axe), before.practice(axe) + 500);
    assert!(test.client.unsaved);
}
