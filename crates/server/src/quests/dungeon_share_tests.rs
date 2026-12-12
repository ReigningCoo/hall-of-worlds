use shared::id::Id;
use shared::protocol::CharacterId;
use shared::quest::{DungeonWay, Hook, Quest, Target};

use super::accept::accept;
use super::dungeon::{RESET_AFTER, enter, quest_ended, site_of};
use super::dungeon_reset::reset_due;
use super::dungeon_share::{credit_mates, went_in};
use super::dungeon_tests::a_dungeon;
use super::tests::NOW;
use crate::ServerWorlds;
use crate::connections::tests::TestClient;
use crate::storage::SiteId;

/// Another character, played by the same client from now on.
const MATE: u128 = 77;

/// In the town, then a cellar quest taken, which goes straight into the
/// character's own copy.
fn taken_and_in(test: &mut TestClient) -> (Quest, SiteId) {
    let (town, quest) = a_dungeon(test, DungeonWay::Cellar);
    assert!(crate::sites::test_enter_poi(
        &mut test.client,
        &mut test.world,
        town,
        0
    ));
    assert!(accept(
        &mut test.client,
        &mut test.world,
        quest.id,
        NOW,
        false
    ));
    let site = site_of(&test.client, quest.id).unwrap();
    assert_eq!(visit_site(test), Some(site));
    (quest, site)
}

fn visit_site(test: &TestClient) -> Option<SiteId> {
    test.client.visit.as_ref().map(crate::sites::Visit::id)
}

/// Every tick's noting of who is inside, with nobody inside any more.
fn nobody_inside(test: &mut TestClient) {
    let seed = test.world.seed;
    let world = std::mem::replace(&mut test.world, crate::ServerWorld::new(seed));
    let mut worlds = ServerWorlds::with_home(world);
    super::note_copies(&[], &mut worlds);
    test.world = worlds.into_home();
}

#[test]
fn a_group_mate_going_in_joins_the_copy_another_is_inside() {
    let mut test = TestClient::new();
    let (quest, site) = taken_and_in(&mut test);
    let first = test.client.entity_id();
    assert!(crate::sites::leave_dungeon(
        &mut test.client,
        &mut test.world
    ));
    // The first character is still inside, as far as the server knows.
    went_in(&mut test.world, site, first);
    test.client.character_id = Some(CharacterId(Id::for_test(MATE)));
    test.client.set_mates_for_test(vec![first]);
    assert!(enter(&mut test.client, &mut test.world, quest.id, false));
    assert_eq!(visit_site(&test), Some(site));
    // Out again, and not in a group: a copy of their own.
    assert!(crate::sites::leave_dungeon(
        &mut test.client,
        &mut test.world
    ));
    test.client.set_mates_for_test(Vec::new());
    assert!(enter(&mut test.client, &mut test.world, quest.id, false));
    let own = site_of(&test.client, quest.id);
    assert_ne!(own, Some(site));
    assert_eq!(visit_site(&test), own);
}

#[test]
fn a_copy_is_not_reset_while_a_mate_is_inside() {
    let mut test = TestClient::new();
    let (_, site) = taken_and_in(&mut test);
    assert!(crate::sites::leave_dungeon(
        &mut test.client,
        &mut test.world
    ));
    let quest = *test.client.character.quests.dungeons.keys().next().unwrap();
    let left = test.client.character.quests.dungeons[&quest].left.unwrap();
    went_in(&mut test.world, site, Id::for_test(MATE));
    assert!(reset_due(
        &mut test.client,
        &mut test.world,
        left + 2 * RESET_AFTER
    ));
    assert!(test.world.sites.contains_key(&site));
    assert!(test.client.character.quests.dungeons[&quest].left.is_some());
    // Once they have left, it resets.
    nobody_inside(&mut test);
    assert!(reset_due(
        &mut test.client,
        &mut test.world,
        left + 2 * RESET_AFTER
    ));
    assert!(!test.world.sites.contains_key(&site));
}

#[test]
fn a_copy_ended_while_a_mate_is_inside_goes_once_they_leave() {
    let mut test = TestClient::new();
    let (quest, site) = taken_and_in(&mut test);
    went_in(&mut test.world, site, Id::for_test(MATE));
    assert!(quest_ended(&mut test.client, &mut test.world, quest.id));
    assert_ne!(visit_site(&test), Some(site));
    assert!(test.world.sites.contains_key(&site));
    nobody_inside(&mut test);
    assert!(!test.world.sites.contains_key(&site));
}

#[test]
fn a_kill_in_a_shared_copy_counts_for_mates_holding_the_quest() {
    let mut test = TestClient::new();
    let (quest, site) = taken_and_in(&mut test);
    let (step, kind) = (quest.steps.iter().enumerate())
        .find_map(|(i, step)| match step.target {
            Target::Dungeon {
                hook: Hook::Kills(kind),
                ..
            } => Some((i, kind)),
            _ => None,
        })
        .expect("a cellar's kills");
    let count = |test: &TestClient| test.client.character.quests.taken[&quest.id].counts[step];
    let killer = Id::for_test(MATE);
    let world = &mut test.world;
    // Not a mate of the killer: nothing.
    let alone = std::slice::from_mut(&mut test.client);
    credit_mates(alone, world, (site, 0), kind, &[killer]);
    assert_eq!(alone[0].character.quests.taken[&quest.id].counts[step], 0);
    test.client.set_mates_for_test(vec![killer]);
    let mates = std::slice::from_mut(&mut test.client);
    credit_mates(mates, world, (site, 0), kind, &[killer]);
    // On another level it doesn't count.
    credit_mates(mates, world, (site, 1), kind, &[killer]);
    assert_eq!(count(&test), 1);
}
