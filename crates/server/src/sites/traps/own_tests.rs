//! Players' own traps (traps plan PR 6): Detect Traps naming a trap and its
//! safety, setting one from what is carried (never in a town, at most 10,
//! gone after 2 real days, catching no players) and disarming one known,
//! its piece left on the ground.

use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::ItemForm;
use shared::poi::PoiKind;
use shared::protocol::{ClientMessage, Landed, ServerMessage};
use shared::skill::SkillId;
use shared::trap::{
    DISARMING, Device, Disarmed, Look, MOST_OWN_TRAPS, OWN_TRAP_SECONDS, SETTING, Safety,
    SafetyKind, SetRefused, SetTrap, Setter, TrapAsk, TrapForm, TrapPiece, work_ms,
};

use super::play_tests::{cave, cell, place, set, snare, snared};
use super::traps_on;
use crate::connections::tests::TestClient;
use crate::ids::new_id;

const SNARE: TrapPiece = TrapPiece::Device(Device::Snare);

/// Gives the player a snare to set; its id.
fn give_snare(test: &mut TestClient) -> shared::id::Id {
    let mut item = Item::new(new_id(), ItemKind::Trap);
    item.form = Some(ItemForm::Trap(TrapForm { piece: SNARE }));
    let id = item.id;
    let inventory = &mut test.client.inventory;
    inventory
        .give(item, StackLimits::NONE, &mut new_id)
        .unwrap();
    id
}

/// Asks `ask`, lets the work on `piece` be done, and what landed.
pub(super) fn work(test: &mut TestClient, ask: TrapAsk, piece: TrapPiece) -> Vec<Landed> {
    let mut answers = test.send(&[ClientMessage::Trap(ask)]);
    test.land_for(work_ms(piece) / 50 + 5);
    answers.extend(std::iter::from_fn(|| test.end.receive().unwrap()));
    (answers.into_iter())
        .filter_map(|message| match message {
            ServerMessage::AbilityLanded { landed, .. } => Some(landed),
            _ => None,
        })
        .collect()
}

fn now() -> u64 {
    crate::quests::unix_now().max(0) as u64
}

fn practised(test: &TestClient, path: &str) -> bool {
    test.client
        .sheet
        .skills
        .practice(SkillId::find(path).unwrap())
        > 0
}

#[test]
fn detecting_finds_a_trap_with_its_kind_and_its_safety() {
    let mut cave = cave();
    let place = place(&cave.test);
    let mut hidden = snare(cave.to, Setter::Site);
    let lever = (cave.from.0 as i32, cave.from.1 as i32);
    hidden.safety = Some(Safety::new(SafetyKind::Lever, lever));
    let id = hidden.id;
    set(&mut cave.test, hidden);
    let map = cave.test.client_map();
    let found = (0..2000).any(|second| {
        let (client, world) = (&mut cave.test.client, &mut cave.test.world);
        client.look_for_traps(world, (second, map), Look::Detecting, (100, 0))
    });
    assert!(found);
    let known = cave.test.client.remembered_trap(place, id).unwrap();
    assert_eq!(known.piece, Some(SNARE));
    assert!(known.safety);
}

#[test]
fn a_snare_set_is_the_setters_and_catches_no_player() {
    let mut cave = cave();
    let item = give_snare(&mut cave.test);
    let at = cell(cave.to);
    let ask = TrapAsk::Set {
        item,
        at,
        after: None,
    };
    let landed = work(&mut cave.test, ask, SNARE);
    let set = |landed: &Landed| matches!(landed, Landed::TrapSet(Ok(_)));
    assert!(landed.iter().any(set), "{landed:?}");
    assert!(cave.test.client.inventory.find(item).is_none(), "used up");
    let place = place(&cave.test);
    let me = cave.test.client.entity_id();
    let traps = traps_on(&mut cave.test.world, place).to_vec();
    assert_eq!(traps.len(), 1);
    assert_eq!(traps[0].setter, Setter::Character(me));
    assert!(traps[0].expires.is_some_and(|end| end > now()));
    assert!(practised(&cave.test, SETTING));
    assert!(
        cave.test
            .client
            .remembered_trap(place, traps[0].id)
            .is_some()
    );
    cave.test.steps(&[cave.step]);
    assert!(!snared(&cave.test));
}

#[test]
fn no_trap_is_set_in_a_town() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevEnterSite {
        kind: PoiKind::Village,
        seed: 1,
        level: 0,
        ruin: 0,
    }]);
    let item = give_snare(&mut test);
    let (x, y) = test.client.visit.as_ref().unwrap().position();
    let at = cell((x, y));
    let ask = TrapAsk::Set {
        item,
        at,
        after: None,
    };
    let landed = work(&mut test, ask, SNARE);
    assert!(
        landed.contains(&Landed::TrapSet(Err(SetRefused::NotHere))),
        "{landed:?}"
    );
    assert!(test.client.inventory.find(item).is_some(), "kept");
}

#[test]
fn ten_at_most_and_each_gone_after_two_days() {
    let mut cave = cave();
    let place = place(&cave.test);
    let me = cave.test.client.entity_id();
    let start = now();
    for x in 0..MOST_OWN_TRAPS as i64 {
        let at = cell((cave.from.0 + 30 + x, cave.from.1));
        let trap = SetTrap::own(new_id(), SNARE, at, Quality::Common, me, start);
        cave.test
            .client
            .keep_own_trap(place, trap.id, trap.expires.unwrap());
        set(&mut cave.test, trap);
    }
    let (client, world) = (&mut cave.test.client, &mut cave.test.world);
    assert_eq!(client.own_traps_now(world, start), MOST_OWN_TRAPS);
    let item = give_snare(&mut cave.test);
    let at = cell(cave.to);
    let ask = TrapAsk::Set {
        item,
        at,
        after: None,
    };
    let landed = work(&mut cave.test, ask, SNARE);
    assert!(
        landed.contains(&Landed::TrapSet(Err(SetRefused::TooMany))),
        "{landed:?}"
    );

    let later = start + OWN_TRAP_SECONDS;
    let (client, world) = (&mut cave.test.client, &mut cave.test.world);
    assert_eq!(client.own_traps_now(world, later), 0);
    assert!(traps_on(world, place).is_empty(), "expired ones taken off");
}

#[test]
fn a_known_trap_disarmed_leaves_its_snare_on_the_ground() {
    let mut cave = cave();
    let place = place(&cave.test);
    let disarming = SkillId::find(DISARMING).unwrap();
    cave.test.client.sheet.skills.practise(disarming, 1_000_000);
    // Someone else's: setting it off catches no player.
    let mut done = false;
    for _ in 0..30 {
        let snare = snare(cave.to, Setter::Character(new_id()));
        let id = snare.id;
        cave.test.client.learn_trap(place, &snare, false);
        set(&mut cave.test, snare);
        let landed = work(&mut cave.test, TrapAsk::Disarm { trap: id }, SNARE);
        let outcome = landed.iter().find_map(|landed| match landed {
            Landed::Disarmed(outcome) => Some(*outcome),
            _ => None,
        });
        assert!(outcome.is_some(), "{landed:?}");
        if outcome == Some(Disarmed::Done) {
            assert!(
                traps_on(&mut cave.test.world, place)
                    .iter()
                    .all(|t| t.id != id)
            );
            assert_eq!(cave.test.client.remembered_trap(place, id), None);
            done = true;
            break;
        }
        super::own::remove_trap(&mut cave.test.world, place, id);
    }
    assert!(done);
    assert!(practised(&cave.test, DISARMING));
    let visit = cave.test.client.visit.as_ref().unwrap();
    let saved = cave
        .test
        .world
        .site(visit.id)
        .levels
        .get(&visit.index)
        .cloned();
    let ground = saved.map(|level| level.ground).unwrap_or_default();
    let snares = (ground.values().flat_map(|bag| bag.iter()))
        .filter(|item| matches!(&item.form, Some(ItemForm::Trap(form)) if form.piece == SNARE))
        .count();
    assert_eq!(snares, 1);
}

#[test]
fn detect_traps_toggles_and_turns_search_off() {
    let mut cave = cave();
    let use_ability = |ability| ClientMessage::UseAbility {
        ability,
        target: None,
    };
    let answers = cave
        .test
        .send(&[use_ability(shared::ability::Ability::Search)]);
    assert!(answers.contains(&ServerMessage::Searching(true)));
    let answers = cave
        .test
        .send(&[use_ability(shared::ability::Ability::DetectTraps)]);
    assert!(answers.contains(&ServerMessage::DetectingTraps(true)));
    assert!(answers.contains(&ServerMessage::Searching(false)));
    let answers = cave
        .test
        .send(&[use_ability(shared::ability::Ability::DetectTraps)]);
    assert!(answers.contains(&ServerMessage::DetectingTraps(false)));
}

#[test]
fn a_trap_taken_off_is_led_on_to_by_none() {
    let mut cave = cave();
    let place = place(&cave.test);
    let (mut first, second) = (snare(cave.to, Setter::Site), snare(cave.from, Setter::Site));
    first.links.next.push(second.id);
    let (kept, gone) = (first.id, second.id);
    set(&mut cave.test, first);
    set(&mut cave.test, second);
    assert!(super::own::remove_trap(&mut cave.test.world, place, gone));
    let traps = traps_on(&mut cave.test.world, place);
    assert_eq!(traps.len(), 1);
    assert_eq!(traps[0].id, kept);
    assert!(traps[0].links.next.is_empty());
}
