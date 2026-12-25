//! Gear for hirelings (companions plan PR 13, companions' home plan PR 3):
//! what they take through the trade window (anything there is room for),
//! changing into what is better and locking it on, handing back what it
//! replaced, morale raised by its worth; taking it back while they lie
//! knocked out, morale falling but never to 0 by it; and their owner never
//! attacking them.

use shared::ability::Ability;
use shared::companion::{CompanionAsk, CompanionKind, Pay};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::{ItemOrder, make_item};
use shared::rng::Seed;
use shared::vitals::Points;

use super::tests::{kept, mob};
use super::{Rolled, ask, at_own, give, give_gear, hireling_takes, loot_here, traded};
use crate::connections::tests::TestClient;
use crate::entities::{Harmer, harm_mob};
use crate::ground::GroundAction;
use crate::ids::new_id;
use crate::storage::SiteId;

/// A player in a castle with a hireling beside them (paid 40 a day) owning
/// nothing at all.
fn with_bare_hireling() -> (TestClient, Id, (SiteId, u32)) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(11));
    let given = (rolled, CompanionKind::Hireling, "Tom".to_owned());
    let id = give(&mut test.client, &test.world, given, None).expect("given");
    test.client.companions.kept[0].save.companion.pay = Pay::new(40, 0);
    kept(&mut test);
    let (place, _) = test.world.escortee_at(id).expect("on the level");
    let gear = gear_of(&test, id).expect("it keeps its gear");
    for item in gear {
        test.world.take_from_companion(place, id, item.id);
    }
    assert!(gear_of(&test, id).unwrap().is_empty());
    kept(&mut test);
    (test, id, place)
}

/// What hireling `id` has, each with all in it.
fn gear_of(test: &TestClient, id: Id) -> Option<Vec<Item>> {
    let mob = mob(test, id)?;
    Some(mob.companion()?.gear.clone()?.spilled())
}

/// A Common sword, the same each run for `n`, carried by the player.
fn carry_sword(test: &mut TestClient, n: u128) -> Id {
    let order = ItemOrder::plain(ItemKind::Sword, Quality::Common);
    let id = Id::for_test(800 + n);
    let sword = make_item(
        &order,
        CreatureKind::Human,
        id,
        Seed::new(5),
        None,
        &mut new_id,
    );
    let stand_ins = &mut shared::id::stand_ins();
    (test.client.inventory)
        .give(sword, StackLimits::NONE, stand_ins)
        .expect("room for it");
    id
}

fn morale(test: &TestClient) -> u8 {
    test.client.companions.kept[0].save.companion.morale.value()
}

/// Hands the sword over as completing a trade does.
fn hand_over(test: &mut TestClient, id: Id, sword: Id) -> Vec<Item> {
    let item = test.client.inventory.hand_over(sword).expect("carried");
    let mut back = Vec::new();
    let worth = give_gear(&mut test.client, &mut test.world, id, vec![item], &mut back);
    assert!(traded(&mut test.client, &mut test.world, id, worth, 0));
    back
}

#[test]
fn a_hireling_changes_into_what_is_better_and_carries_the_rest() {
    let (mut test, id, _) = with_bare_hireling();
    let first = carry_sword(&mut test, 1);
    assert!(hireling_takes(&test.client, &test.world, id, first));
    let before = morale(&test);
    assert!(hand_over(&mut test, id, first).is_empty());
    let gear = gear_of(&test, id).unwrap();
    // Changed into, and locked on so it never swaps it out by itself.
    assert!(gear.iter().any(|item| item.id == first && item.locked));
    // Its kit follows its gear (its default script with it).
    assert!(mob(&test, id).unwrap().companion().unwrap().kit.heavy);
    assert!(morale(&test) >= before);
    assert!(test.client.companions.kept[0].save.gear.is_some());
    // The same sword again is no better, but it carries it.
    let second = carry_sword(&mut test, 2);
    assert!(hireling_takes(&test.client, &test.world, id, second));
    // Something not its own to judge is never refused here.
    assert!(hireling_takes(
        &test.client,
        &test.world,
        Id::for_test(9),
        second
    ));
}

#[test]
fn what_is_no_better_goes_into_its_pack_unlocked() {
    let (mut test, id, _) = with_bare_hireling();
    let first = carry_sword(&mut test, 1);
    let second = carry_sword(&mut test, 2);
    assert!(hand_over(&mut test, id, first).is_empty());
    assert!(hand_over(&mut test, id, second).is_empty());
    let gear = mob(&test, id)
        .unwrap()
        .companion()
        .unwrap()
        .gear
        .clone()
        .unwrap();
    assert!(gear.worn.iter().any(|item| item.id == first));
    let carried = gear.find(second).expect("in its pack");
    assert!(!carried.locked);
    assert!(gear.worn.iter().all(|item| item.id != second));
}

#[test]
fn let_go_it_hands_back_only_what_was_locked_on_it() {
    let (mut test, id, _) = with_bare_hireling();
    let first = carry_sword(&mut test, 1);
    let second = carry_sword(&mut test, 2);
    hand_over(&mut test, id, first);
    hand_over(&mut test, id, second);
    assert!(ask(
        &mut test.client,
        &mut test.world,
        CompanionAsk::Dismiss(id),
        6
    ));
    assert!(test.client.companions.kept.is_empty());
    let received = test.client.received_items();
    assert!(received.iter().any(|item| item.id == first && !item.locked));
    assert!(
        received.iter().all(|item| item.id != second),
        "it keeps the rest"
    );
}

#[test]
fn knocked_out_its_gear_is_taken_back_at_a_cost_to_morale() {
    let (mut test, id, place) = with_bare_hireling();
    let sword = carry_sword(&mut test, 1);
    hand_over(&mut test, id, sword);
    assert!(loot_here(&test.client, &test.world).is_empty());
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
    kept(&mut test);
    // It lies in the next cell, out of reach: its owner goes to it.
    let lies = mob(&test, id).expect("on the level").position;
    test.client.visit.as_mut().unwrap().move_for_test(lies);
    let loot = loot_here(&test.client, &test.world);
    assert_eq!(loot.len(), 1);
    assert!(loot[0].items.iter().any(|item| item.id == sword));
    // Morale low: taking it back never leaves it at 0.
    let save = &mut test.client.companions.kept[0].save.companion;
    save.morale.fall_keeping_one(save.morale.value() - 2);
    let (stayed, cost) = crate::ground::act(
        &mut test.client,
        &mut test.world,
        GroundAction::Bin { item: sword },
    );
    assert!(stayed && cost == 0);
    assert!(
        gear_of(&test, id)
            .unwrap()
            .iter()
            .all(|item| item.id != sword)
    );
    assert_eq!(morale(&test), 1);
    assert!(loot_here(&test.client, &test.world).is_empty());
}

#[test]
fn its_owner_never_attacks_it() {
    let (test, id, _) = with_bare_hireling();
    assert!(at_own(&test.client, Ability::Attack, Some(id)));
    assert!(at_own(&test.client, Ability::RangedAttack, Some(id)));
    assert!(!at_own(&test.client, Ability::Magic, Some(id)));
    assert!(!at_own(
        &test.client,
        Ability::Attack,
        Some(Id::for_test(9))
    ));
}

#[test]
fn someone_elses_companion_takes_nothing() {
    let (mut test, id, _) = with_bare_hireling();
    let sword = carry_sword(&mut test, 1);
    // Still on the level, but no longer the player's own.
    test.client.companions.kept.clear();
    assert!(crate::entities::give(&mut test.client, &mut test.world, sword, id).is_err());
    let carried = test.client.inventory.clone().spilled();
    assert!(carried.iter().any(|item| item.id == sword), "kept");
}
