//! Mobs drinking potions (mob combat abilities plan PR 6).

use shared::brewing::drunk;
use shared::creature::CreatureKind;
use shared::facing::Heading;
use shared::grimoire::Grimoire;
use shared::herb::Stat;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use shared::item_form::ItemForm;
use shared::potion::{BottleForm, Contents, Dose, Liquid};
use shared::protocol::{Busy, ClientMessage};
use shared::vitals::Points;

use super::super::super::gear::record_of;
use super::super::super::tests::{CASTLE, player, run};
use super::super::super::{ATTACK_GAP, Doing, Mob, cells_apart};
use super::super::heal_reserve;
use super::carried::potions_of;
use super::need::{DRINK_AT_LEAST, HEAL_AT, for_health, for_mana};
use crate::connections::tests::TestClient;
use crate::ids::new_id;

#[test]
fn it_drinks_for_health_once_hurt_and_sooner_with_nobody_next_to_it() {
    assert_eq!(for_health(HEAL_AT - 1, false), 0);
    assert!(for_health(HEAL_AT, false) >= DRINK_AT_LEAST);
    assert!(
        for_health(60, true) < DRINK_AT_LEAST,
        "pressed, only badly hurt"
    );
    assert!(for_health(90, true) >= DRINK_AT_LEAST);
    assert_eq!(for_mana(false, false), 0);
    assert!(for_mana(true, false) >= DRINK_AT_LEAST);
    assert!(for_mana(true, true) < DRINK_AT_LEAST);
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

/// A goblin carrying `potions`.
fn carrying(potions: impl IntoIterator<Item = Item>) -> Inventory {
    let mut carrying = Inventory {
        creature: CreatureKind::Goblin,
        size: CreatureKind::Goblin.def().inventory,
        ..Inventory::default()
    };
    for potion in potions {
        (carrying.give(potion, StackLimits::NONE, &mut new_id)).expect("room");
    }
    carrying
}

#[test]
fn it_drinks_no_potion_that_harms() {
    let gear = carrying([
        potion(&[(Stat::Health, 6)]),
        potion(&[(Stat::Health, 8), (Stat::Strength, -2)]),
    ]);
    let potions = potions_of(&gear);
    assert_eq!(potions.len(), 2);
    assert_eq!(potions[0].helps(Stat::Health), Some(6));
    assert_eq!(potions[0].helps(Stat::Mana), None);
    assert_eq!(potions[1].helps(Stat::Health), None);
}

/// A goblin carrying `gear`, `apart` cells east of the player, going after
/// them, having lost `hurt` (0 to 100) of its Health; the level's other mobs
/// gone.
fn hurt_goblin(apart: i64, gear: Inventory, hurt: u32) -> TestClient {
    goblin_made(apart, gear, hurt, |_, _| {})
}

/// As `hurt_goblin`, changed by `change` (given the tick) before it is hurt.
fn goblin_made(
    apart: i64,
    gear: Inventory,
    hurt: u32,
    change: impl FnOnce(&mut Mob, u64),
) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[CASTLE]);
    let visit = test.client.visit.as_ref().unwrap();
    let (x, y) = visit.room_to_walk_east(apart + 4);
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    test.client.heading = Heading::EAST;
    let me = test.client.entity_id();
    let site = test.client.visit.as_ref().unwrap().id();
    let tick = test.world.action_clock.ticks();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let mob = population.remake_for_test(0, CreatureKind::Goblin, (x + apart, y));
    mob.heading = Heading::WEST;
    mob.regear(&gear, tick);
    change(mob, tick);
    mob.doing = Doing::Going {
        after: me,
        last_seen: (x, y),
        gap: ATTACK_GAP,
    };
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

fn gear(test: &mut TestClient) -> Inventory {
    let mob = the_mob(test);
    let site = mob.kept_with(test.client.visit.as_ref().unwrap().id());
    let keep = (mob.id, mob.home_level, mob.home);
    record_of(&mut test.world, site, keep).gear.clone().unwrap()
}

fn drank(test: &TestClient) -> usize {
    let id = the_mob(test).id;
    (test.world.busy.iter())
        .filter(|&&(who, busy, _)| who == id && busy == Busy::Drink)
        .count()
}

#[test]
fn a_hurt_mob_drinks_its_health_potion_and_keeps_the_bottle() {
    let mut test = hurt_goblin(6, carrying([potion(&[(Stat::Health, 8)])]), 70);
    let before = the_mob(&test).health(test.world.action_clock.ticks());
    run(&mut test, 30);
    assert_eq!(drank(&test), 1, "never drank, or drank twice");
    let mob = the_mob(&test);
    assert!(mob.health(test.world.action_clock.ticks()) > before);
    assert!(mob.fight.drink.potions.is_empty());
    let gear = gear(&mut test);
    assert!(gear.potion_stacks().is_empty(), "the potion is still there");
    assert_eq!(gear.count_of(ItemKind::Bottle), 1, "no empty bottle");
}

/// How far from the player the mob stood when it drank, within `ticks`.
fn drank_apart(test: &mut TestClient, ticks: u64) -> Option<i64> {
    for _ in 0..ticks {
        run(test, 1);
        if drank(test) > 0 {
            let mob = the_mob(test).position;
            return Some(cells_apart(mob, player(test)));
        }
    }
    None
}

#[test]
fn next_to_its_enemy_it_drinks_only_when_badly_hurt() {
    let health = || carrying([potion(&[(Stat::Health, 8)])]);
    // Only hurt, it may drink once it has got away.
    let mut test = hurt_goblin(1, health(), 60);
    let apart = drank_apart(&mut test, 60);
    assert!(apart.is_none_or(|apart| apart > 1), "drank next to them");
    let mut test = hurt_goblin(1, health(), 90);
    assert!(drank_apart(&mut test, 30).is_some(), "never drank");
}

#[test]
fn a_mob_drinks_the_same_potion_only_once_its_cooldown_is_over() {
    let two = [potion(&[(Stat::Health, 8)]), potion(&[(Stat::Health, 6)])];
    let mut test = hurt_goblin(6, carrying(two), 95);
    run(&mut test, 100);
    assert_eq!(drank(&test), 1, "drank twice in 5 s");
    assert_eq!(the_mob(&test).fight.drink.potions.len(), 1);
}

#[test]
fn a_mob_unhurt_keeps_its_potions() {
    let mut test = hurt_goblin(6, carrying([potion(&[(Stat::Health, 8)])]), 0);
    run(&mut test, 30);
    assert_eq!(drank(&test), 0);
    assert_eq!(gear(&mut test).potion_stacks().len(), 1);
}

/// Makes `mob` a caster out of Mana, its only heal one it could cast with its
/// Mana full, or one it never could.
fn out_of_mana(mob: &mut Mob, tick: u64, could_heal: bool) {
    mob.attributes.will = 110;
    let limits = mob.limits();
    let grimoire = Grimoire::built_in();
    mob.id = (1..100_000)
        .map(Id::for_test)
        .find(|&id| {
            mob.id = id;
            let Some(magic) = mob.magic(&grimoire) else {
                return false;
            };
            let heals = heal_reserve(&magic, Points(u32::MAX)).is_some();
            heals && heal_reserve(&magic, Points::whole(limits.mana)).is_some() == could_heal
        })
        .expect("such a goblin");
    mob.vitals
        .drain_mana(Points::whole(limits.mana), limits, tick);
}

#[test]
fn a_caster_drinks_mana_only_for_a_heal_it_could_cast() {
    for could_heal in [true, false] {
        let mana = carrying([potion(&[(Stat::Mana, 1)])]);
        let mut test = goblin_made(6, mana, 0, |mob, tick| out_of_mana(mob, tick, could_heal));
        run(&mut test, 30);
        assert_eq!(drank(&test), usize::from(could_heal), "{could_heal}");
    }
}

#[test]
fn a_caster_that_can_never_heal_itself_drinks_for_health() {
    let health = carrying([potion(&[(Stat::Health, 8)])]);
    let mut test = goblin_made(6, health, 70, |mob, tick| out_of_mana(mob, tick, false));
    run(&mut test, 30);
    assert_eq!(drank(&test), 1);
}

#[test]
fn a_potions_attributes_count_in_fights() {
    let mut test = hurt_goblin(6, carrying([]), 0);
    let tick = test.world.action_clock.ticks();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let mob = &mut population.mobs[0];
    let strength = Contents::new([Dose {
        stat: Stat::Strength,
        step: 6,
    }]);
    for effect in drunk(&strength, Quality::Common, tick).effects {
        mob.spells.lay(effect);
    }
    mob.refresh_spells(tick);
    let moved = mob.spells.attributes().expect("its attributes moved");
    assert!(moved.strength > mob.attributes.strength);
}

#[test]
fn a_mob_made_with_a_bottle_carries_a_potion_it_can_drink() {
    let land = shared::mob::Habitat::typical(shared::climate::Biome::Tundra);
    let made_at = TestClient::new().world.made_now();
    let gear = [(ItemKind::Bottle, Some(Quality::Common))];
    let attributes = shared::sheet::Attributes::default();
    let carrying = super::super::super::gear::dressed(
        CreatureKind::Goblin,
        &attributes,
        &gear,
        0,
        made_at,
        &land,
    );
    let potions = potions_of(&carrying);
    assert_eq!(potions.len(), 1);
    let helps = potions[0]
        .helps(Stat::Health)
        .or(potions[0].helps(Stat::Mana));
    assert!(helps.is_some_and(|steps| steps >= 4));
}
