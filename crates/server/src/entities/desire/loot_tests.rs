//! Looting (mob combat abilities plan PR 7): mobs taking gear worth it to
//! them, from the ground and from bodies, and a potion in a fight.

use shared::behaviour::Desire;
use shared::creature::CreatureKind;
use shared::facing::Heading;
use shared::herb::Stat;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind, MadeAt, Quality, StackLimits};
use shared::item_form::{ItemForm, ItemOrder, make_item};
use shared::potion::{BottleForm, Contents, Dose, Liquid};
use shared::protocol::ClientMessage;
use shared::spot::Spot;
use shared::vitals::Points;
use shared::world::WorldSeed;

use super::super::gear::record_of;
use super::super::tests::{CASTLE, run};
use super::super::{ATTACK_GAP, Doing, Mob};
use super::have::Have;
use super::worth::{KEEP_POTIONS, worth_it};
use crate::connections::tests::TestClient;
use crate::ids::new_id;
use crate::storage::SiteId;

/// A `kind` of item made for a kobold at `quality`, the same every run.
fn make(kind: ItemKind, quality: Quality) -> Item {
    let made_at = MadeAt {
        world: WorldSeed::new(1).id(),
        minute: 0,
    };
    let order = ItemOrder::plain(kind, quality);
    let id = Id::for_test(kind as u128 + 1);
    let creature = CreatureKind::Kobold;
    make_item(&order, creature, id, id.seed(), Some(made_at), &mut new_id)
}

/// A kobold's empty inventory.
fn empty() -> Inventory {
    Inventory {
        creature: CreatureKind::Kobold,
        outfitted: true,
        size: CreatureKind::Kobold.def().inventory,
        ..Inventory::default()
    }
}

/// A kobold's inventory wearing `worn`.
fn wearing(worn: impl IntoIterator<Item = Item>) -> Inventory {
    let mut gear = empty();
    for item in worn {
        gear.wear_new(item).expect("it goes on");
    }
    gear
}

/// A bottle of a potion of these doses.
fn potion(doses: &[(Stat, i16)]) -> Item {
    let doses = doses.iter().map(|&(stat, step)| Dose { stat, step });
    let liquid = Liquid::Potion(Contents::new(doses));
    let mut bottle = Item::new(new_id(), ItemKind::Bottle);
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(Some(liquid), 0)));
    bottle.quality = Some(Quality::Common);
    bottle
}

/// A kobold `apart` cells east of the player, wearing and carrying `gear`
/// (kept as its saved gear), having lost `hurt` (0 to 100) of its Health;
/// the level's other mobs gone. The player is in god mode unless `seen`.
fn kobold(apart: i64, gear: Inventory, hurt: u32, seen: bool) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[CASTLE]);
    let visit = test.client.visit.as_ref().unwrap();
    let (x, y) = visit.room_to_walk_east(apart + 4);
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    test.client.heading = Heading::EAST;
    test.client.god_mode = !seen;
    let site = test.client.visit.as_ref().unwrap().id();
    let tick = test.world.action_clock.ticks();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let mob = population.remake_for_test(0, CreatureKind::Kobold, (x + apart, y));
    mob.heading = Heading::WEST;
    mob.regear(&gear, tick);
    let limits = mob.limits();
    let most = mob.health(tick);
    (mob.vitals).hurt(Points(most.0 * hurt / 100), limits, tick, 0);
    let keep = (mob.id, mob.home_level, mob.home);
    let site = mob.kept_with(site);
    population.mobs.truncate(1);
    population.due.clear();
    population.due.insert((tick, population.mobs[0].id));
    record_of(&mut test.world, site, keep).gear = Some(gear);
    test
}

fn the_mob(test: &TestClient) -> Mob {
    test.world.populations.0.values().next().unwrap().mobs[0].clone()
}

fn place(test: &TestClient) -> (SiteId, u32) {
    *test.world.populations.0.keys().next().unwrap()
}

fn gear(test: &mut TestClient) -> Inventory {
    let mob = the_mob(test);
    let site = mob.kept_with(place(test).0);
    let keep = (mob.id, mob.home_level, mob.home);
    record_of(&mut test.world, site, keep).gear.clone().unwrap()
}

/// Lays these down `east` cells east of the player.
fn lay(test: &mut TestClient, east: i64, items: Vec<Item>) -> Spot {
    let (x, y) = test.client.visit.as_ref().unwrap().position();
    let (site, index) = place(test);
    let at = Spot::middle_of((x + east, y));
    let level = test.world.site_mut(site).levels.entry(index).or_default();
    level.ground.entry(at).or_default().extend(items);
    at
}

/// Every item lying on the mob's level.
fn on_ground(test: &mut TestClient) -> Vec<Item> {
    let (site, index) = place(test);
    let level = test.world.site(site).levels.get(&index);
    level.map_or_else(Vec::new, |level| {
        level.ground.values().flatten().cloned().collect()
    })
}

fn judged(gear: &Inventory, desire: Desire, item: &Item) -> bool {
    let mut test = kobold(4, gear.clone(), 0, false);
    let mob = the_mob(&test);
    let grimoire = test.world.populations.5.clone();
    let worth = worth_it(&Have::of(&mob, &grimoire), desire, item);
    test.client.god_mode = false;
    worth
}

#[test]
fn a_better_weapon_is_worth_it_a_worse_one_isnt() {
    let sword = make(ItemKind::Sword, Quality::Common);
    let knife = make(ItemKind::Knife, Quality::Poor);
    assert!(
        judged(&empty(), Desire::Weapons, &sword),
        "a sword beats bare hands"
    );
    assert!(judged(&wearing([knife.clone()]), Desire::Weapons, &sword));
    assert!(!judged(&wearing([sword]), Desire::Weapons, &knife));
}

#[test]
fn potions_it_would_drink_are_kept_up_to_a_few() {
    let health = potion(&[(Stat::Health, 6)]);
    assert!(judged(&empty(), Desire::Potions, &health));
    assert!(
        !judged(&empty(), Desire::Potions, &potion(&[(Stat::Mana, 6)])),
        "no caster"
    );
    let harmful = potion(&[(Stat::Health, 6), (Stat::Strength, -2)]);
    assert!(!judged(&empty(), Desire::Potions, &harmful));
    let mut full = empty();
    for _ in 0..KEEP_POTIONS {
        (full.give(potion(&[(Stat::Health, 6)]), StackLimits::NONE, &mut new_id)).unwrap();
    }
    assert!(!judged(&full, Desire::Potions, &health));
}

#[test]
fn it_takes_a_better_weapon_and_drops_its_old_one() {
    // Both hands full, so the sword can only go where the knife is.
    let knife = make(ItemKind::Knife, Quality::Poor);
    let shield = make(ItemKind::Shield, Quality::Common);
    let sword = make(ItemKind::Sword, Quality::Common);
    let (knife_id, sword_id) = (knife.id, sword.id);
    let mut test = kobold(4, wearing([knife, shield]), 0, false);
    lay(&mut test, 2, vec![sword]);
    run(&mut test, 300);
    let gear = gear(&mut test);
    assert!(
        gear.worn.iter().any(|item| item.id == sword_id),
        "{:?}",
        gear.worn
    );
    assert!(!gear.worn.iter().any(|item| item.id == knife_id));
    assert!(on_ground(&mut test).iter().any(|item| item.id == knife_id));
    assert!(!on_ground(&mut test).iter().any(|item| item.id == sword_id));
    let main = shared::combat::Wielded::of(&gear).main;
    assert_eq!(the_mob(&test).wielded.main, main, "worked out again");
}

#[test]
fn a_free_hand_keeps_the_old_weapon_in_it() {
    let knife = make(ItemKind::Knife, Quality::Poor);
    let sword = make(ItemKind::Sword, Quality::Common);
    let (knife_id, sword_id) = (knife.id, sword.id);
    let mut test = kobold(4, wearing([knife]), 0, false);
    lay(&mut test, 2, vec![sword]);
    run(&mut test, 300);
    let gear = gear(&mut test);
    for id in [knife_id, sword_id] {
        assert!(
            gear.worn.iter().any(|item| item.id == id),
            "{:?}",
            gear.worn
        );
    }
}

#[test]
fn it_leaves_what_is_no_better_than_its_own() {
    let sword = make(ItemKind::Sword, Quality::Common);
    let knife = make(ItemKind::Knife, Quality::Poor);
    let knife_id = knife.id;
    let mut test = kobold(4, wearing([sword]), 0, false);
    lay(&mut test, 2, vec![knife]);
    run(&mut test, 300);
    assert!(on_ground(&mut test).iter().any(|item| item.id == knife_id));
    assert!(!matches!(the_mob(&test).doing, Doing::Taking { .. }));
}

#[test]
fn it_loots_a_body() {
    let sword = make(ItemKind::Sword, Quality::Common);
    let sword_id = sword.id;
    let mut test = kobold(4, empty(), 0, false);
    let mut dead = the_mob(&test);
    dead.id = new_id();
    let (x, y) = test.client.visit.as_ref().unwrap().position();
    dead.spot = Spot::middle_of((x + 2, y));
    let (site, index) = place(&test);
    crate::corpses::leave(&mut test.world, (site, index), &dead, vec![sword]);
    run(&mut test, 300);
    let gear = gear(&mut test);
    assert!(
        gear.worn.iter().any(|item| item.id == sword_id),
        "{:?}",
        gear.worn
    );
}

#[test]
fn in_a_fight_it_goes_for_a_potion_only_when_it_would_drink_it() {
    let health = potion(&[(Stat::Health, 6)]);
    let mut test = kobold(4, empty(), 90, true);
    let me = test.client.entity_id();
    let at = lay(&mut test, 6, vec![health.clone()]);
    let set_fighting = |test: &mut TestClient| {
        let (x, y) = test.client.visit.as_ref().unwrap().position();
        let population = test.world.populations.0.values_mut().next().unwrap();
        population.mobs[0].doing = Doing::Going {
            after: me,
            last_seen: (x, y),
            gap: ATTACK_GAP,
        };
    };
    set_fighting(&mut test);
    run(&mut test, 1);
    let mob = the_mob(&test);
    assert!(
        matches!(mob.doing, Doing::Taking { at: bag, .. } if bag == at),
        "{:?}",
        mob.doing
    );
    // Barely hurt, it fights on.
    let mut test = kobold(4, empty(), 10, true);
    lay(&mut test, 6, vec![health]);
    set_fighting(&mut test);
    run(&mut test, 1);
    assert!(!matches!(the_mob(&test).doing, Doing::Taking { .. }));
}

#[test]
fn a_locked_weapon_is_never_swapped_out() {
    let sword = make(ItemKind::Sword, Quality::Common);
    let mut knife = make(ItemKind::Knife, Quality::Poor);
    let shield = make(ItemKind::Shield, Quality::Common);
    // Both hands full, so the sword could only go where the knife is.
    assert!(judged(
        &wearing([knife.clone(), shield.clone()]),
        Desire::Weapons,
        &sword
    ));
    knife.locked = true;
    assert!(
        !judged(&wearing([knife, shield]), Desire::Weapons, &sword),
        "its owner locked the knife on it (companions' home plan PR 2)"
    );
}
