//! The companions down the left: told when they change, their Health and Mana
//! when new or changed beyond refilling, knocking out told.

use shared::companion::{CompanionKind, CompanionNews};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::protocol::ServerMessage;
use shared::rng::Seed;

use super::tests::{kept, told, with_wolf};
use super::{Rolled, give, tell_shown};
use crate::connections::tests::TestClient;

/// A tick: kept, then shown; what the client was sent.
fn tick(test: &mut TestClient) -> Vec<ServerMessage> {
    kept(test);
    tell_shown(std::slice::from_mut(&mut test.client));
    test.send(&[])
}

fn vitals_of(sent: &[ServerMessage], id: Id) -> usize {
    let theirs = |m: &&ServerMessage| matches!(m, ServerMessage::Vitals { who: Some(who), .. } if *who == id);
    sent.iter().filter(theirs).count()
}

fn shown(sent: &[ServerMessage]) -> Vec<CompanionNews> {
    let news = told(sent).into_iter();
    news.filter(|news| matches!(news, CompanionNews::Shown(_)))
        .collect()
}

#[test]
fn the_owner_is_shown_their_companion_with_its_health_once() {
    let (mut test, id) = with_wolf();
    let me = test.client.entity_id();
    let sent = tick(&mut test);
    let [CompanionNews::Shown(list)] = &shown(&sent)[..] else {
        panic!("shown once: {sent:?}");
    };
    assert_eq!(list.len(), 1);
    let look = &list[0].look;
    assert_eq!((look.id, look.name.as_deref()), (id, Some("Rex")));
    let companion = look.companion.as_ref().expect("whose");
    assert_eq!(companion.owner, me);
    assert!(!companion.out);
    assert_eq!(vitals_of(&sent, id), 1);
    // Nothing changed: nothing told.
    let again = tick(&mut test);
    assert!(shown(&again).is_empty());
    assert_eq!(vitals_of(&again, id), 0);
}

#[test]
fn on_the_world_map_its_health_is_told_too() {
    let mut test = TestClient::new();
    let rolled = Rolled::new(CreatureKind::Wolf, Seed::new(7));
    let given = (rolled, CompanionKind::Pet, "Rex".to_owned());
    let id = give(&mut test.client, &test.world, given, None).expect("given");
    assert!(test.client.visit.is_none());
    assert_eq!(vitals_of(&tick(&mut test), id), 1);
}

#[test]
fn knocked_out_it_is_shown_so_with_its_health() {
    let (mut test, id) = with_wolf();
    tick(&mut test);
    let now = test.world.action_clock.ticks();
    assert!(test.world.knock_out_companion(id, now));
    let sent = tick(&mut test);
    let [CompanionNews::Shown(list)] = &shown(&sent)[..] else {
        panic!("shown again: {sent:?}");
    };
    assert!(list[0].look.companion.as_ref().unwrap().out);
    assert_eq!(vitals_of(&sent, id), 1, "its Health, now none");
}
