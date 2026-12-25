//! Pets trained in tricks and doing them (companions plan PR 9): a session
//! landing after its time, tricks taken up only once known, coins fetched
//! handed over, a scout's report when back, Guard spot keeping to its cell.

use shared::companion::training::{TRAIN_SECONDS, TRAINING};
use shared::companion::{
    CompanionAsk, CompanionNews, CompanionRefusal, Trained, Trick, TrickReport,
};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::skill::SkillId;

use super::ask;
use super::tests::{kept, mob, told, with_wolf};
use crate::connections::tests::TestClient;

fn save(test: &TestClient, id: Id) -> shared::companion::Companion {
    let kept = test.client.companions.kept.iter();
    let save = kept.map(|kept| &kept.save).find(|s| s.companion.id == id);
    save.expect("theirs").companion.clone()
}

fn teach(test: &mut TestClient, id: Id, trick: Trick) {
    let kept = test.client.companions.kept.iter_mut();
    let save = kept
        .map(|kept| &mut kept.save)
        .find(|s| s.companion.id == id);
    save.unwrap().companion.learn(trick);
}

fn tie_mut(test: &mut TestClient, id: Id) -> &mut crate::entities::companion::Tie {
    let mut mobs = test
        .world
        .populations
        .0
        .values_mut()
        .flat_map(|p| &mut p.mobs);
    let mob = mobs.find(|mob| mob.id == id).expect("on the level");
    mob.companion_mut().expect("a companion")
}

fn asked(test: &mut TestClient, what: CompanionAsk) -> Vec<CompanionNews> {
    let world = &mut test.world;
    assert!(ask(&mut test.client, world, what, 6));
    told(&test.send(&[]))
}

#[test]
fn a_session_brings_a_trick_nearer_and_practises_training() {
    let (mut test, id) = with_wolf();
    test.send(&[]);
    let skill = SkillId::find(TRAINING).unwrap();
    let before = test.client.sheet.skills.practice(skill);
    let train = CompanionAsk::Train {
        who: id,
        trick: Trick::Scout,
    };
    assert!(asked(&mut test, train.clone()).is_empty());
    // A second session can't start while one goes on.
    let busy = asked(&mut test, train);
    assert_eq!(busy, [CompanionNews::Refused(CompanionRefusal::Busy)]);
    let ticks = TRAIN_SECONDS * ACTION_TICKS_PER_SECOND as u64;
    test.world.action_clock.advance(ticks - 1);
    kept(&mut test);
    assert_eq!(save(&test, id).progress(Trick::Scout), 0);
    test.world.action_clock.advance(1);
    kept(&mut test);
    let done = save(&test, id).progress(Trick::Scout);
    assert!(done > 0, "{done}");
    let news = told(&test.send(&[]));
    let landed = |n: &CompanionNews| matches!(n, CompanionNews::Trained { who, trick: Trick::Scout, outcome: Trained::Progress(p) } if *who == id && *p == done);
    assert!(news.iter().any(landed), "{news:?}");
    assert!(test.client.sheet.skills.practice(skill) > before);
}

#[test]
fn a_pet_out_of_reach_cant_be_trained_and_one_wandering_off_breaks_it_off() {
    let (mut test, id) = with_wolf();
    test.send(&[]);
    let train = CompanionAsk::Train {
        who: id,
        trick: Trick::FetchCoins,
    };
    assert!(asked(&mut test, train.clone()).is_empty());
    let far = {
        let (x, y) = test.client.visit.as_ref().unwrap().position();
        (x + 6, y)
    };
    let mut mobs = test
        .world
        .populations
        .0
        .values_mut()
        .flat_map(|p| &mut p.mobs);
    mobs.find(|mob| mob.id == id).unwrap().put(far);
    kept(&mut test);
    let news = told(&test.send(&[]));
    assert!(news.contains(&CompanionNews::Trained {
        who: id,
        trick: Trick::FetchCoins,
        outcome: Trained::Interrupted,
    }));
    let refused = asked(&mut test, train);
    assert_eq!(
        refused,
        [CompanionNews::Refused(CompanionRefusal::NotBeside)]
    );
}

#[test]
fn only_a_trick_it_knows_is_taken_up_and_a_stance_calls_it_back() {
    let (mut test, id) = with_wolf();
    test.send(&[]);
    let guard = CompanionAsk::Trick {
        who: id,
        trick: Some(Trick::GuardSpot),
    };
    let refused = asked(&mut test, guard.clone());
    assert_eq!(
        refused,
        [CompanionNews::Refused(CompanionRefusal::UnknownTrick)]
    );
    teach(&mut test, id, Trick::GuardSpot);
    asked(&mut test, guard);
    assert_eq!(save(&test, id).trick, Some(Trick::GuardSpot));
    kept(&mut test);
    let at = mob(&test, id).unwrap().position;
    assert_eq!(tie_mut(&mut test, id).guarding(), Some(at));
    let follow = CompanionAsk::Stance {
        who: id,
        stance: shared::companion::Stance::Follow,
    };
    asked(&mut test, follow);
    assert_eq!(save(&test, id).trick, None);
    kept(&mut test);
    assert_eq!(tie_mut(&mut test, id).guarding(), None);
    assert_eq!(tie_mut(&mut test, id).stay, None);
}

#[test]
fn coins_fetched_are_handed_over_beside_their_owner() {
    let (mut test, id) = with_wolf();
    test.send(&[]);
    let before = test.client.inventory.coins_carried();
    let coins = shared::item::coin_items(250, 99, None, &mut crate::ids::new_id);
    tie_mut(&mut test, id).tricks.fetched = coins;
    kept(&mut test);
    assert_eq!(test.client.inventory.coins_carried(), before + 250);
    let news = told(&test.send(&[]));
    let fetched = CompanionNews::Report {
        who: id,
        report: TrickReport::Fetched { copper: 250 },
    };
    assert!(news.contains(&fetched), "{news:?}");
}

#[test]
fn a_scout_sets_off_the_way_its_owner_faces_and_tells_what_it_saw_when_back() {
    let (mut test, id) = with_wolf();
    test.send(&[]);
    teach(&mut test, id, Trick::Scout);
    test.client.heading = shared::facing::Heading::EAST;
    let scout = CompanionAsk::Trick {
        who: id,
        trick: Some(Trick::Scout),
    };
    asked(&mut test, scout);
    kept(&mut test);
    let owner = test.client.visit.as_ref().unwrap().position();
    let scouting = tie_mut(&mut test, id).tricks.scout.clone().expect("out");
    assert_eq!(scouting.goal, (owner.0 + 15, owner.1));
    let wolf = shared::creature::CreatureKind::Wolf;
    let tie = tie_mut(&mut test, id);
    let scout = tie.tricks.scout.as_mut().unwrap();
    scout.seen = vec![(Id::for_test(50), wolf), (Id::for_test(51), wolf)];
    scout.back = true;
    kept(&mut test);
    let news = told(&test.send(&[]));
    let report = (news.iter()).find_map(|n| match n {
        CompanionNews::Report { report, .. } => Some(report.clone()),
        _ => None,
    });
    assert_eq!(
        report,
        Some(TrickReport::Scouted {
            way: Some(shared::companion::Compass::East),
            seen: vec![(wolf, 2)],
        })
    );
    assert_eq!(save(&test, id).trick, None);
}

/// No room for anything more in the player's pack.
fn nothing_fits(test: &mut TestClient) {
    let pack = &mut test.client.inventory;
    pack.items.clear();
    pack.worn.clear();
    pack.bag_slots.clear();
    // What sizes a player's own grid (`strength_room`), not `size`.
    pack.own_cells = Some(0);
}

/// Has the wolf fetched `copper` in coins.
fn fetches(test: &mut TestClient, id: Id, copper: u64) {
    let coins = shared::item::coin_items(copper, 99, None, &mut crate::ids::new_id);
    tie_mut(test, id).tricks.fetched = coins;
}

#[test]
fn coins_there_is_no_room_for_stay_with_it() {
    let (mut test, id) = with_wolf();
    nothing_fits(&mut test);
    fetches(&mut test, id, 250);
    kept(&mut test);
    assert_eq!(test.client.inventory.coins_carried(), 0);
    assert!(!tie_mut(&mut test, id).tricks.fetched.is_empty());
}

#[test]
fn leaving_the_world_its_coins_reach_its_owner_first() {
    for full in [false, true] {
        let (mut test, id) = with_wolf();
        if full {
            nothing_fits(&mut test);
        }
        let before = test.client.inventory.coins_carried();
        fetches(&mut test, id, 250);
        super::all_coins_back(&mut test.client, &mut test.world);
        assert!(tie_mut(&mut test, id).tricks.fetched.is_empty());
        let carried = test.client.inventory.coins_carried() - before;
        let boxed = test.client.received_items().is_empty();
        assert_eq!(
            (carried, boxed),
            if full { (0, false) } else { (250, true) }
        );
    }
}

#[test]
fn the_cell_it_was_told_to_stay_on_is_forgotten_on_another_level() {
    let (mut test, id) = with_wolf();
    let (_, spot) = test.world.escortee_at(id).unwrap();
    tie_mut(&mut test, id).stay = Some(spot.cell());
    kept(&mut test);
    assert_eq!(tie_mut(&mut test, id).stay, Some(spot.cell()), "kept here");
    assert!(crate::sites::put_out(&mut test.client, &mut test.world));
    kept(&mut test);
    test.enter_a_castle();
    kept(&mut test);
    assert_eq!(tie_mut(&mut test, id).stay, None);
}
