//! What calling off work, swapping what is held, dying and coming back leave
//! a player owing.

use shared::ability::Ability;
use shared::alcohol::{COLLAPSE_TICKS, Stage};
use shared::bonus::Source;
use shared::cooking::{CookOrder, OrderInput, OrderStep, Tool};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Item, ItemKind, StackLimits};
use shared::livestock::Livestock;
use shared::protocol::{ClientMessage, Landed, ServerMessage};
use shared::ranged::{Design, Tangle, hold};
use shared::world::WorldSeed;

use super::shoot::tests::{archer, arm, run as fly, shoot};
use super::tests::{beside, received, run};
use crate::ServerWorld;
use crate::connections::Action;
use crate::connections::tests::TestClient;
use crate::storage::{Storage, tests::TestFolder};

/// How long a hold lasts here: 10 seconds.
const HELD_TICKS: u64 = 200;

/// A net holds the player still from now for `HELD_TICKS`: until when.
fn net(test: &mut TestClient) -> u64 {
    let now = test.world.action_clock.ticks();
    let net = hold(Tangle::Netted, now, HELD_TICKS * 50);
    test.client.lay_effect(net, now);
    now + HELD_TICKS
}

fn ready(test: &TestClient, tick: u64) -> bool {
    test.client.ready_for_test(tick)
}

/// `count` runs of an egg in a bowl.
fn eggs(count: u32) -> ClientMessage {
    ClientMessage::Cook(CookOrder {
        bench: None,
        rows: 1,
        sources: Vec::new(),
        steps: vec![OrderStep {
            tool: Tool::Bowl,
            column: 0,
            row: 0,
            height: 1,
            inputs: vec![OrderInput::Food {
                stack: Id::for_test(91),
                count: 1,
            }],
        }],
        culture: None,
        count,
    })
}

/// A player in a castle with a bowl and four eggs.
fn cook() -> TestClient {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let hen = Livestock::built_in().get("chicken").unwrap();
    let eggs = shared::farmyard::new_egg(hen, 4, Id::for_test(91), None).unwrap();
    let new_id = &mut shared::id::stand_ins();
    for item in [eggs, Item::new(Id::for_test(92), ItemKind::Bowl)] {
        let given = test.client.inventory.give(item, StackLimits::NONE, new_id);
        assert!(given.is_ok());
    }
    test
}

fn started(answers: &[ServerMessage]) -> bool {
    let began = |m: &ServerMessage| matches!(m, ServerMessage::AbilityStarted { who: None, .. });
    answers.iter().any(began)
}

#[test]
fn work_stopped_leaves_a_hold_as_long_as_it_lasts() {
    let mut test = cook();
    assert!(started(&test.send(&[eggs(1)])));
    let until = net(&mut test);
    let now = test.world.action_clock.ticks();
    assert!(test.client.stop_collecting(now));
    assert!(!ready(&test, until - 1), "still held");
    assert!(ready(&test, until), "the work's own time comes back");
}

#[test]
fn an_attack_called_off_leaves_a_hold_as_long_as_it_lasts() {
    let (mut test, mob) = beside(CreatureKind::Dwarf);
    let attack = ClientMessage::UseAbility {
        ability: Ability::Attack,
        target: Some(mob),
    };
    assert!(started(&test.send(&[attack])));
    let until = net(&mut test);
    test.send(&[ClientMessage::CancelAbility]);
    assert!(!ready(&test, until - 1), "still held");
    assert!(ready(&test, until + 20));
}

#[test]
fn a_shot_fizzles_once_another_weapon_is_held() {
    let (mut test, _) = archer(Design::Longbow, 0);
    assert!(started(&test.send(&[shoot(None)])));
    let bow = test.client.inventory.held_launcher().unwrap().item.id;
    assert!(test.client.inventory.hand_over(bow).is_some());
    arm(&mut test, Design::ShortBow);
    assert!(test.client.inventory.held_launcher().is_some());
    let said = fly(&mut test, 200);
    let landed = said.iter().find_map(|message| match message {
        ServerMessage::AbilityLanded { landed, .. } => Some(*landed),
        _ => None,
    });
    assert_eq!(landed, Some(Landed::Fizzled));
}

#[test]
fn an_order_sent_while_a_run_winds_up_is_not_taken() {
    let mut test = cook();
    assert!(started(&test.send(&[eggs(1)])));
    test.time_passes = false;
    test.send(&[eggs(3)]);
    let kept = test.client.cooking.as_ref().map(|order| order.count);
    assert_eq!(kept, Some(1), "the run under way is of the first order");
    assert!(test.client.waiting.is_empty());
    // Once stopped, another is taken.
    test.send(&[ClientMessage::CancelAbility, eggs(3)]);
    let kept = test.client.cooking.as_ref().map(|order| order.count);
    assert_eq!(kept, Some(3));
}

#[test]
fn dying_ends_a_collapse() {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let now = test.world.action_clock.ticks();
    test.client.sheet.alcohol.collapsed_until = now + COLLAPSE_TICKS;
    test.client.sheet.alcohol.milli = 20_000;
    test.client.sheet.alcohol.at = now;
    assert!(test.client.keep_alcohol(now));
    assert_eq!(test.client.sheet.alcohol_stage(), Some(Stage::Collapsed));
    assert!(!ready(&test, now));
    super::struck::killed(&mut test.client, &mut test.world, now);
    let collapsed = |test: &TestClient| {
        let mut sources = test.client.sheet.effects.0.iter().map(|it| it.source);
        sources.any(|source| source == Source::Alcohol(Stage::Collapsed))
    };
    assert!(!collapsed(&test));
    assert!(test.client.keep_alcohol(now + 1));
    assert!(!collapsed(&test), "and not again");
    assert!(test.client.sheet.alcohol_stage().is_some(), "still drunk");
    assert!(ready(&test, now + 1));
}

#[test]
fn coming_back_while_held_they_owe_what_is_left() {
    let folder = TestFolder::new();
    let seed = WorldSeed::new(1);
    let storage = Storage::in_folder(&folder.0, seed.id());
    let mut test = TestClient::of(ServerWorld::open(seed, storage).unwrap());
    let until = net(&mut test);
    test.world.action_clock.advance(HELD_TICKS / 2);
    test.client.save(&mut test.world);
    test.client.unsaved = false;
    let world = test.leave();
    world.storage.finish_writing();
    let test = TestClient::of(world);
    assert!(!ready(&test, until - 1), "still held");
    assert!(ready(&test, until), "no longer than it lasts");
}

#[test]
fn steps_are_counted_by_the_server() {
    let mut test = TestClient::new();
    test.time_passes = false;
    test.client.energy.spend(0, 210, 1_000_000);
    let map = test.client_map();
    let step = shared::movement::Step::new(1, 0).unwrap();
    // One for a map they have left counts too: the client counted it.
    let steps = [(map + 7, 1), (map, 900), (map, 3)];
    let steps = steps.map(|(map, number)| ClientMessage::Step { map, number, step });
    test.send(&steps);
    let counts = test.client.waiting.iter().map(|action| match action {
        Action::Step { number, count, .. } => (*number, *count),
        other => panic!("{other:?}"),
    });
    assert_eq!(counts.collect::<Vec<_>>(), vec![(900, 2), (3, 3)]);
}

#[test]
fn work_done_leaves_nothing_owed() {
    let mut test = cook();
    test.send(&[eggs(1)]);
    run(&mut test, 250, false);
    let landed = |m: &ServerMessage| {
        matches!(
            m,
            ServerMessage::AbilityLanded {
                landed: Landed::Cooked { .. },
                ..
            }
        )
    };
    assert!(received(&mut test).iter().any(landed));
    assert!(ready(&test, test.world.action_clock.ticks()));
}
