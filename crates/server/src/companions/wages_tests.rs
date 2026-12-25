//! Hirelings' wages and morale (companions plan PR 11): a day's wage taken
//! from coins carried (half at the inn), missed with morale falling, a share
//! of coins picked up owed with the next wage, gifts to the cap, deeds to the
//! top, being knocked out, and leaving once morale runs out.

use shared::companion::morale_rules::{DRIFT_A_DAY, MISSED_WAGE, knocked_out_fall};
use shared::companion::{CompanionKind, CompanionNews, GIFT_CAP, MORALE_MOST, Morale, Pay};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::rng::Seed;
use shared::vitals::Points;

use super::tests::{kept, mob, told};
use super::{Rolled, deed, give, picked_up, traded};
use crate::connections::tests::TestClient;
use crate::entities::{Harmer, harm_mob};

/// A player in a castle with a hireling paid `wage` a day and `share`% of
/// coins, beside them, carrying `copper`.
fn with_hireling(wage: u32, share: u8, copper: u64) -> (TestClient, Id) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    if copper > 0 {
        let limits = test.world.stacks;
        (test.client.inventory)
            .receive_coins(copper, limits, None, &mut crate::ids::new_id)
            .unwrap();
    }
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(11));
    let given = (rolled, CompanionKind::Hireling, "Tom".to_owned());
    let id = give(&mut test.client, &test.world, given, None).expect("given");
    test.client.companions.kept[0].save.companion.pay = Pay::new(wage, share);
    kept(&mut test);
    let _ = test.send(&[]);
    (test, id)
}

/// The hireling's save as it is now.
fn companion(test: &TestClient) -> shared::companion::Companion {
    test.client.companions.kept[0].save.companion.clone()
}

/// Puts the wage clock a day and a minute back, then keeps a tick.
fn a_day_later(test: &mut TestClient) {
    let now = test.world.minutes();
    test.client.companions.wage_clock = Some((test.world.seed, now - 24.0 * 60.0 - 1.0));
    kept(test);
}

#[test]
fn a_days_wage_is_taken_from_the_coins_carried() {
    let (mut test, id) = with_hireling(40, 0, 1_000);
    kept(&mut test);
    a_day_later(&mut test);
    assert_eq!(test.client.inventory.coins_carried(), 960);
    let news = told(&test.send(&[]));
    assert!(news.contains(&CompanionNews::Wage {
        who: id,
        copper: 40,
        paid: true
    }));
}

#[test]
fn a_wage_is_never_taken_from_locked_coins() {
    let (mut test, id) = with_hireling(40, 0, 1_000);
    kept(&mut test);
    for placed in &mut test.client.inventory.items {
        placed
            .item
            .set_locked(placed.item.kind.coin_value().is_some());
    }
    a_day_later(&mut test);
    assert_eq!(test.client.inventory.coins_carried(), 1_000);
    let news = told(&test.send(&[]));
    assert!(news.contains(&CompanionNews::Wage {
        who: id,
        copper: 40,
        paid: false
    }));
}

#[test]
fn kept_at_the_inn_a_hireling_takes_half() {
    let (mut test, _) = with_hireling(41, 0, 1_000);
    kept(&mut test);
    test.client.companions.kept[0].save.at_inn = true;
    a_day_later(&mut test);
    assert_eq!(test.client.inventory.coins_carried(), 1_000 - 21);
}

#[test]
fn kept_at_the_inn_it_is_paid_from_the_room_chest_first() {
    use shared::chest::{Chest, Storage, Stored};
    use shared::item::{Item, ItemKind};
    let (mut test, _) = with_hireling(41, 0, 1_000);
    kept(&mut test);
    test.client.companions.kept[0].save.at_inn = true;
    test.client.companions.kept[0].save.companion.morale = Morale::new(40);
    let at = crate::quests::tutorial::own_chest(Default::default()).expect("a chest");
    let mut stored = Stored::new(Storage::Chest(Chest::Large));
    let silver = Item::new(Id::for_test(70), ItemKind::SilverCoin);
    stored.put(silver).unwrap();
    test.client.inn.room.stores.insert(at, stored);
    a_day_later(&mut test);
    assert_eq!(
        test.client.inventory.coins_carried(),
        1_000,
        "none carried spent"
    );
    assert_eq!(test.client.inn.room.stores[&at].coins_to_spend(), 100 - 21);
    // Paid while kept, morale drifts back towards a new hireling's.
    assert_eq!(companion(&test).morale.value(), 40 + DRIFT_A_DAY);
}

#[test]
fn a_missed_wage_lowers_morale_and_at_nothing_they_leave() {
    let (mut test, id) = with_hireling(40, 0, 0);
    kept(&mut test);
    let before = companion(&test).morale.value();
    a_day_later(&mut test);
    assert_eq!(companion(&test).morale.value(), before - MISSED_WAGE);
    let news = told(&test.send(&[]));
    assert!(news.contains(&CompanionNews::Wage {
        who: id,
        copper: 40,
        paid: false
    }));
    test.client.companions.kept[0].save.companion.morale = Morale::new(MISSED_WAGE);
    a_day_later(&mut test);
    assert!(test.client.companions.kept.is_empty());
    assert!(mob(&test, id).is_none(), "gone from the level");
    let news = told(&test.send(&[]));
    assert!(news.contains(&CompanionNews::Left {
        who: id,
        name: "Tom".into()
    }));
}

#[test]
fn coins_picked_up_owe_a_share_paid_with_the_next_wage() {
    let (mut test, _) = with_hireling(40, 25, 1_000);
    assert!(picked_up(&mut test.client, &mut test.world, 200));
    assert_eq!(companion(&test).owed_share, 50);
    a_day_later(&mut test);
    assert_eq!(test.client.inventory.coins_carried(), 1_000 - 90);
    assert_eq!(companion(&test).owed_share, 0);
}

#[test]
fn gifts_raise_morale_only_to_the_cap_and_deeds_to_the_top() {
    let (mut test, id) = with_hireling(40, 0, 0);
    assert!(traded(&mut test.client, &mut test.world, id, 40, 0));
    assert_eq!(companion(&test).morale.value(), 60 + 10);
    assert!(traded(&mut test.client, &mut test.world, id, 4_000, 0));
    assert_eq!(companion(&test).morale.value(), GIFT_CAP);
    assert!(deed(&mut test.client, &mut test.world));
    assert_eq!(companion(&test).morale.value(), MORALE_MOST);
}

#[test]
fn knocked_out_with_its_owner_holding_back_it_loses_more() {
    let (mut test, id) = with_hireling(40, 0, 0);
    let (place, _) = test.world.escortee_at(id).unwrap();
    let foe = Harmer {
        id: Id::for_test(999),
        position: (0, 0),
        kind: CreatureKind::Human,
        member: None,
        struck: None,
        critical: false,
        how: shared::combat::HarmKind::Blow,
    };
    let tick = test.world.action_clock.ticks();
    harm_mob(
        &mut test.world,
        (place, place.1),
        id,
        Points::whole(10_000),
        foe,
        tick,
    );
    assert!(mob(&test, id).unwrap().knocked_out());
    kept(&mut test);
    let fall = knocked_out_fall(1000, false);
    assert_eq!(companion(&test).morale.value(), 60 - fall);
}

#[test]
fn let_go_they_are_paid_the_share_owed_first() {
    let (mut test, id) = with_hireling(40, 25, 0);
    assert!(picked_up(&mut test.client, &mut test.world, 200));
    let go = |test: &mut TestClient| {
        assert!(super::ask(
            &mut test.client,
            &mut test.world,
            shared::companion::CompanionAsk::Dismiss(id),
            6
        ));
        told(&test.send(&[]))
    };
    let refused = shared::companion::CompanionRefusal::OwedShare { copper: 50 };
    assert!(go(&mut test).contains(&CompanionNews::Refused(refused)));
    assert_eq!(test.client.companions.kept.len(), 1, "still theirs");
    let limits = test.world.stacks;
    (test.client.inventory)
        .receive_coins(60, limits, None, &mut crate::ids::new_id)
        .unwrap();
    go(&mut test);
    assert!(test.client.companions.kept.is_empty());
    assert_eq!(test.client.inventory.coins_carried(), 10);
}
