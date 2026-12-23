use shared::inn::{self, UPSTAIRS, spots};
use shared::mob::Occupation;
use shared::protocol::{ClientMessage, ServerMessage, Tutorial};

use super::tests::{in_the_inn, run, tick};
use super::{InnRole, SECOND};
use crate::connections::tests::TestClient;
use crate::entities::Mob;
use crate::storage::SiteId;

fn garricks(test: &TestClient, place: (SiteId, u32)) -> Vec<&Mob> {
    let Some(population) = test.world.populations.0.get(&place) else {
        return Vec::new();
    };
    (population.mobs.iter())
        .filter(|mob| mob.inn == Some(InnRole::Innkeeper))
        .collect()
}

fn is_garrick(mob: &Mob) -> bool {
    let title = mob.title.as_ref().expect("named");
    title.occupation == Occupation::Innkeeper
        && title.person.given == "Garrick"
        && title.person.family.as_deref() == Some("Tailor")
        && mob.kind == shared::creature::CreatureKind::Human
        && mob.gender == shared::gender::Gender::Male
        && mob.appearance.hair(mob.kind).beard != shared::body::Beard::None
        && !mob.wearing().is_empty()
        && (mob.wearing().iter()).all(|item| item.quality == Some(shared::item::Quality::Legendary))
}

/// A new character just come into the inn: the client and their floor.
fn new_character() -> (TestClient, (SiteId, u32)) {
    let mut test = TestClient::new();
    test.client.world = Some(test.world.seed.id());
    assert!(super::super::start_in_inn(&mut test.client));
    test.send(&[]);
    let visit = test.client.visit.as_ref().expect("in the inn");
    let place = (visit.id(), visit.index());
    (test, place)
}

/// Lets a second go by, telling the client what the server would, and
/// returns what it was told.
fn second(test: &mut TestClient) -> Vec<ServerMessage> {
    for _ in 0..SECOND {
        tick(test);
        crate::sites::inn::tell_welcomes(std::slice::from_mut(&mut test.client), &mut test.world);
    }
    test.send(&[])
}

/// Onto the stairs and down them.
fn downstairs(test: &mut TestClient) {
    let visit = test.client.visit.as_mut().expect("in the inn");
    visit.position = shared::spot::Spot::middle_of(spots::STAIRS);
    test.send(&[ClientMessage::Down]);
}

#[test]
fn the_instance_has_its_own_garrick_wandering_and_stopping_the_staff() {
    let (mut test, place) = in_the_inn();
    let keeper = garricks(&test, place);
    assert_eq!(keeper.len(), 1);
    assert!(is_garrick(keeper[0]));
    assert!(keeper[0].peaceful() && keeper[0].seen_by.is_none());
    // At half his staff's pace.
    let mobs = &test.world.populations.0[&place].mobs;
    let staff = (mobs.iter())
        .find(|mob| matches!(mob.inn, Some(InnRole::Staff(_))) && mob.kind == keeper[0].kind)
        .expect("a human among the staff");
    assert_eq!(keeper[0].pace(), staff.pace() / 2);
    let id = keeper[0].id;
    let mut places = std::collections::BTreeSet::new();
    let mut held = false;
    for _ in 0..240 {
        run(&mut test, 1);
        let folk = &test.world.populations.3.0[&place];
        held |= folk.staff.iter().any(|worker| worker.held.is_some());
        let mobs = &test.world.populations.0[&place].mobs;
        let at = mobs.iter().find(|mob| mob.id == id).expect("still there");
        places.insert(at.position);
    }
    assert!(places.len() > 10, "he wanders: {places:?}");
    assert!(held, "he stops the staff to talk");
}

#[test]
fn a_new_character_is_welcomed_by_their_own_garrick_who_then_leaves() {
    let (mut test, place) = new_character();
    assert_eq!(place.1, UPSTAIRS);
    let mine = garricks(&test, place);
    assert_eq!(mine.len(), 1);
    assert!(is_garrick(mine[0]));
    assert_eq!(mine[0].seen_by, Some(test.client.entity_id()));
    let id = mine[0].id;
    assert!(test.client.seen_entities.contains_key(&id), "they see him");
    // He walks up to them, then tells them about the inn, once.
    let note = ServerMessage::Tutorial(Tutorial::WayInn);
    let mut told = 0;
    for _ in 0..30 {
        told += second(&mut test).iter().filter(|m| **m == note).count();
    }
    assert_eq!(told, 1);
    let at = garricks(&test, place)[0].position;
    let start = inn::welcome().start;
    assert!(
        (at.0 - start.0).abs().max((at.1 - start.1).abs()) <= 1,
        "{at:?}"
    );
    // He waits while they read; once read, he walks out to the stairs and is
    // gone.
    second(&mut test);
    assert_eq!(garricks(&test, place).len(), 1);
    test.send(&[ClientMessage::TutorialRead(Tutorial::WayInn)]);
    for _ in 0..60 {
        second(&mut test);
    }
    assert!(garricks(&test, place).is_empty());
    assert!((test.world.populations.3).1.is_empty());
    // Downstairs, the instance's own carries on.
    downstairs(&mut test);
    let keeper = garricks(&test, (place.0, inn::GROUND));
    assert_eq!(keeper.len(), 1);
    assert!(keeper[0].seen_by.is_none());
}

#[test]
fn nobody_else_sees_another_player_s_garrick() {
    let (mut test, place) = new_character();
    let population = test.world.populations.0.get_mut(&place).expect("in use");
    let mine = (population.mobs.iter_mut())
        .find(|mob| mob.inn == Some(InnRole::Innkeeper))
        .expect("their Garrick");
    let id = mine.id;
    mine.seen_by = Some(shared::id::Id(uuid::Uuid::from_u128(7)));
    test.client.seen_entities.clear();
    test.send(&[]);
    assert!(!test.client.seen_entities.contains_key(&id));
}

#[test]
fn leaving_the_floor_sends_their_garrick_away() {
    let (mut test, place) = new_character();
    downstairs(&mut test);
    second(&mut test);
    assert!(garricks(&test, place).is_empty());
    assert!((test.world.populations.3).1.is_empty());
}
