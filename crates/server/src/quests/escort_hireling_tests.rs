//! Escortees as quest hirelings (companions plan PR 14): joining when met
//! with a free hireling slot, never saved, staying behind at a World Gate,
//! growing impatient, and going home alone at 0 morale.

use shared::companion::escort::{IMPATIENCE_EVERY, IMPATIENCE_FALL};
use shared::companion::{CompanionKind, CompanionNews, HIRED_MORALE};
use shared::creature::CreatureKind;
use shared::protocol::{QuestNews, QuestRefusal, ServerMessage};
use shared::quest::QuestId;
use shared::rng::Seed;
use shared::spot::Spot;

use super::accept::accept;
use super::escort_tests::{escort_quests, meet, state, taken_and_there, tick};
use super::escortee::escortee_id;
use super::tests::NOW;
use crate::companions::Rolled;
use crate::connections::tests::TestClient;
use crate::storage::EscortAt;

/// Ticks a second.
const SECOND: u64 = 20;

fn companion_news(answers: &[ServerMessage]) -> Vec<CompanionNews> {
    (answers.iter())
        .filter_map(|answer| match answer {
            ServerMessage::Companion(news) => Some(news.clone()),
            _ => None,
        })
        .collect()
}

/// A hireling of the player's, filling Leading's limit at no skill (one).
fn hire_one(test: &mut TestClient) {
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(3));
    let given = (rolled, CompanionKind::Hireling, "Ann".to_owned());
    crate::companions::give(&mut test.client, &test.world, given, None).expect("given");
}

fn escort_kept(test: &TestClient, quest: shared::quest::QuestId) -> bool {
    let id = escortee_id(&test.client, quest);
    crate::companions::has_escort(&test.client, id)
}

#[test]
fn met_they_join_as_a_quest_hireling_never_saved() {
    let mut test = TestClient::new();
    let (quest, _, _) = taken_and_there(&mut test);
    meet(&mut test, &quest);
    assert!(escort_kept(&test, quest.id));
    let kinds: Vec<_> = (test.client.companions.kept.iter())
        .map(|kept| kept.save.companion.kind)
        .collect();
    assert_eq!(kinds, vec![CompanionKind::Escort]);
    assert!(test.client.companions.to_save().is_empty());
    // Their mob is the companion's now, beside the player.
    let mob = escortee_id(&test.client, quest.id);
    let here = test.client.visit.as_ref().map(|v| v.population());
    assert_eq!(test.world.escortee_at(mob).map(|at| at.0), here);
}

#[test]
fn with_no_hireling_slot_they_wait_and_say_why_once() {
    let mut test = TestClient::new();
    let (quest, _, _) = taken_and_there(&mut test);
    hire_one(&mut test);
    tick(&mut test);
    test.send(&[]);
    let mob = escortee_id(&test.client, quest.id);
    let (_, spot) = test.world.escortee_at(mob).expect("they wait here");
    test.client
        .visit
        .as_mut()
        .unwrap()
        .move_for_test(spot.cell());
    tick(&mut test);
    assert!(matches!(
        state(&test, &quest),
        Some(EscortAt::Waiting { .. })
    ));
    assert!(!escort_kept(&test, quest.id));
    let refused = |news: &[CompanionNews]| {
        (news.iter())
            .filter(|n| matches!(n, CompanionNews::Refused(_)))
            .count()
    };
    assert_eq!(refused(&companion_news(&test.send(&[]))), 1);
    tick(&mut test);
    assert_eq!(refused(&companion_news(&test.send(&[]))), 0, "told once");
}

#[test]
fn an_escort_quest_is_refused_with_no_hireling_slot() {
    let mut test = TestClient::new();
    let quests = escort_quests(&mut test);
    hire_one(&mut test);
    test.send(&[]);
    // The first on offer (others may need standing or a chain first).
    let quest = (quests.into_iter().map(|(quest, _, _)| quest))
        .find(|quest| {
            assert!(accept(
                &mut test.client,
                &mut test.world,
                quest.id,
                NOW,
                false
            ));
            assert!(!test.client.character.quests.taken.contains_key(&quest.id));
            test.send(&[]).into_iter().any(|answer| {
                matches!(
                    answer,
                    ServerMessage::Quest(QuestNews::Refused {
                        why: QuestRefusal::NoEscortRoom,
                        ..
                    })
                )
            })
        })
        .expect("an escort quest on offer refused for want of room");
    // With the slot free, it is taken.
    test.client.companions.kept.clear();
    assert!(accept(
        &mut test.client,
        &mut test.world,
        quest.id,
        NOW,
        false
    ));
    assert!(test.client.character.quests.taken.contains_key(&quest.id));
}

#[test]
fn they_wont_leave_their_planet_and_wait_by_the_gate() {
    let mut test = TestClient::new();
    let (quest, _, _) = taken_and_there(&mut test);
    meet(&mut test, &quest);
    assert!(crate::sites::put_out(&mut test.client, &mut test.world));
    tick(&mut test);
    let gate = test.client.world_position();
    test.send(&[]);
    assert!(crate::hall::enter(
        &mut test.client,
        &mut test.world,
        Spot::middle_of((0, 1))
    ));
    tick(&mut test);
    assert_eq!(
        state(&test, &quest),
        Some(EscortAt::AtGate {
            x: gate.0,
            y: gate.1
        })
    );
    assert!(!escort_kept(&test, quest.id));
    let answers = test.send(&[]);
    assert_eq!(
        escorts_told(&answers),
        Some((vec![], vec![(quest.id, gate)]))
    );
    let news = companion_news(&answers);
    assert!(
        news.iter()
            .any(|n| matches!(n, CompanionNews::StaysBehind { .. }))
    );
    // Back out on the world map by the gate: with them again.
    test.client.character.hall = None;
    tick(&mut test);
    assert_eq!(state(&test, &quest), Some(EscortAt::With));
    assert!(escort_kept(&test, quest.id));
    let answers = test.send(&[]);
    assert_eq!(escorts_told(&answers), Some((vec![quest.id], vec![])));
}

/// Whose quests' escortees are with the player, and which wait by a gate and
/// where, as last told.
type Told = (Vec<QuestId>, Vec<(QuestId, (i64, i64))>);

fn escorts_told(answers: &[ServerMessage]) -> Option<Told> {
    (answers.iter().rev()).find_map(|answer| match answer {
        ServerMessage::Quest(QuestNews::Escort { with, at_gates, .. }) => {
            Some((with.clone(), at_gates.clone()))
        }
        _ => None,
    })
}

/// Met, with their patience long past: each tick from here counts on.
fn impatient(test: &mut TestClient) -> shared::quest::Quest {
    let (quest, _, _) = taken_and_there(test);
    meet(test, &quest);
    let progress = test.client.character.quests.taken.get_mut(&quest.id);
    progress.expect("taken").escort_seconds = 10_000_000;
    tick(test);
    quest
}

#[test]
fn past_their_patience_morale_falls_every_few_minutes() {
    let mut test = TestClient::new();
    let quest = impatient(&mut test);
    test.world.action_clock.advance(IMPATIENCE_EVERY * SECOND);
    tick(&mut test);
    let want = HIRED_MORALE - IMPATIENCE_FALL;
    let progress = &test.client.character.quests.taken[&quest.id];
    assert_eq!(progress.escort_morale, Some(want));
    let mob = escortee_id(&test.client, quest.id);
    let morale = crate::companions::escort_morale(&test.client, mob).expect("with them");
    assert_eq!(morale.value(), want);
}

#[test]
fn at_no_morale_they_go_home_alone_and_the_quest_fails() {
    let mut test = TestClient::new();
    let quest = impatient(&mut test);
    test.send(&[]);
    test.world.action_clock.advance(3600 * SECOND);
    tick(&mut test);
    let book = &test.client.character.quests;
    assert!(!book.taken.contains_key(&quest.id));
    assert!(book.ended[&quest.id].failed);
    assert!(!escort_kept(&test, quest.id));
    let news = companion_news(&test.send(&[]));
    assert!(
        news.iter()
            .any(|n| matches!(n, CompanionNews::WentHome { .. }))
    );
}

#[test]
fn someone_escorted_cant_be_dismissed() {
    let mut test = TestClient::new();
    let (quest, _, _) = taken_and_there(&mut test);
    meet(&mut test, &quest);
    test.send(&[]);
    let mob = escortee_id(&test.client, quest.id);
    let ask = shared::companion::CompanionAsk::Dismiss(mob);
    assert!(crate::companions::ask(
        &mut test.client,
        &mut test.world,
        ask,
        6
    ));
    assert!(escort_kept(&test, quest.id));
    let news = companion_news(&test.send(&[]));
    assert!(news.contains(&CompanionNews::Refused(
        shared::companion::CompanionRefusal::EscortStays
    )));
}

#[test]
fn coins_given_to_someone_escorted_raise_their_morale() {
    let mut test = TestClient::new();
    let (quest, _, _) = taken_and_there(&mut test);
    meet(&mut test, &quest);
    let mob = escortee_id(&test.client, quest.id);
    let worth = u64::from(shared::companion::escort::ESCORT_GIFT_WAGE);
    let (client, world) = (&mut test.client, &mut test.world);
    assert!(crate::companions::traded(client, world, mob, worth, 0));
    let morale = crate::companions::escort_morale(&test.client, mob).expect("with them");
    assert!(morale.value() > HIRED_MORALE);
    // Kept with the quest, as they are never saved.
    tick(&mut test);
    let progress = &test.client.character.quests.taken[&quest.id];
    assert_eq!(progress.escort_morale, Some(morale.value()));
}
