//! Bleeding (combat feedback plan PR 5): a wound on a mob or a player harms
//! once a second as bleeding, leaves blood, stops on time, and healing
//! stanches it.

use shared::bonus::Source;
use shared::combat::{Bleed, DamageType, HarmKind, Struck};
use shared::creature::CreatureKind;
use shared::hit_location::PartKind;
use shared::protocol::{Landed, ServerMessage};
use shared::vitals::{Points, Vital};

use super::bleed::{bleed, lay_bleeding, stanch};
use super::tests::{beside, mob_health};
use crate::connections::tests::TestClient;
use crate::entities::{Harmer, bleed_mob, bleed_mobs, heal_mob, is_bleeding};

const SECOND: u64 = 20;

fn wound(harm: u32, skill: u64, now: u64) -> Option<Bleed> {
    let struck = Some(Struck {
        part: PartKind::Chest,
        side: None,
        damage: DamageType::Cut,
    });
    Bleed::of(true, struck, Points::whole(harm), skill, now)
}

fn harmer(test: &TestClient) -> Harmer {
    Harmer {
        id: test.client.entity_id(),
        position: test.client.visit.as_ref().unwrap().position(),
        kind: test.client.inventory.creature,
        member: None,
        struck: None,
        critical: true,
        how: HarmKind::Blow,
    }
}

fn place_of(test: &TestClient) -> ((crate::storage::SiteId, u32), u32) {
    let place = *test.world.populations.0.keys().next().unwrap();
    (place, place.1)
}

fn blood_here(test: &TestClient) -> usize {
    let visit = test.client.visit.as_ref().unwrap();
    test.world.blood.spots_on((visit.id(), visit.index())).len()
}

#[test]
fn a_mob_bleeds_once_a_second_until_it_stops() {
    let (mut test, mob) = beside(CreatureKind::Dwarf);
    let at = place_of(&test);
    let tick = test.world.action_clock.ticks();
    let by = harmer(&test);
    assert!(bleed_mob(
        &mut test.world,
        at.0,
        mob,
        wound(2, 100, tick),
        by
    ));
    let full = mob_health(&test, mob).unwrap();
    for _ in 0..SECOND {
        test.world.action_clock.advance(1);
        let now = test.world.action_clock.ticks();
        bleed_mobs(&mut test.world, now);
    }
    let after = mob_health(&test, mob).unwrap();
    assert_eq!(full.milli() - after.milli(), 200, "a second");
    assert!(blood_here(&test) > 0, "blood under it");
    for _ in 0..12 * SECOND {
        test.world.action_clock.advance(1);
        let now = test.world.action_clock.ticks();
        bleed_mobs(&mut test.world, now);
    }
    assert!(!is_bleeding(&test.world, mob), "stopped after 10 s");
    // 10 s at 0.2 a second: the hit again.
    assert_eq!(full.milli() - mob_health(&test, mob).unwrap().milli(), 2000);
}

#[test]
fn healing_stanches_a_mob() {
    let (mut test, mob) = beside(CreatureKind::Dwarf);
    let at = place_of(&test);
    let tick = test.world.action_clock.ticks();
    let by = harmer(&test);
    bleed_mob(&mut test.world, at.0, mob, wound(4, 50, tick), by);
    heal_mob(&mut test.world, at.0, mob, Points::whole(1), tick);
    assert!(!is_bleeding(&test.world, mob));
}

fn health(test: &TestClient) -> Points {
    let tick = test.world.action_clock.ticks();
    let limits = test.client.limits(tick);
    test.client.sheet.vitals.at(Vital::Health, limits, tick)
}

fn bleeding_shown(test: &TestClient) -> bool {
    (test.client.sheet.effects.0.iter()).any(|effect| effect.source == Source::Bleeding)
}

#[test]
fn a_player_bleeds_is_told_and_is_stanched() {
    let (mut test, mob) = beside(CreatureKind::Kobold);
    let _ = test.send(&[]);
    let tick = test.world.action_clock.ticks();
    lay_bleeding(&mut test.client, wound(2, 25, tick), mob, tick);
    assert!(bleeding_shown(&test));
    let full = health(&test);
    for _ in 0..SECOND {
        test.world.action_clock.advance(1);
        let now = test.world.action_clock.ticks();
        bleed(&mut test.client, &mut test.world, now);
    }
    assert!(health(&test) < full, "bled");
    assert!(blood_here(&test) > 0, "blood under them");
    let told: Vec<_> = std::iter::from_fn(|| test.end.receive().unwrap()).collect();
    assert!(told.iter().any(|message| matches!(
        message,
        ServerMessage::AbilityLanded {
            who: Some(who),
            landed: Landed::Hit {
                kind: HarmKind::Bleed,
                ..
            },
            ..
        } if *who == mob
    )));
    assert!(stanch(&mut test.client));
    assert!(!bleeding_shown(&test));
    assert!(test.client.fight.bleed.is_none());
}

#[test]
fn only_a_wound_bleeds() {
    let mut test = TestClient::new();
    let _ = test.send(&[]);
    let full = health(&test);
    let tick = test.world.action_clock.ticks();
    let me = test.client.entity_id();
    lay_bleeding(&mut test.client, None, me, tick);
    for _ in 0..3 * SECOND {
        test.world.action_clock.advance(1);
        let now = test.world.action_clock.ticks();
        bleed(&mut test.client, &mut test.world, now);
    }
    assert_eq!(health(&test), full);
    assert!(!bleeding_shown(&test));
}

#[test]
fn one_that_bleeds_to_death_after_taking_stairs_lies_where_it_died() {
    let (mut test, mob) = beside(CreatureKind::Cattle);
    let (place, _) = place_of(&test);
    let tick = test.world.action_clock.ticks();
    let by = harmer(&test);
    let left = mob_health(&test, mob).unwrap().milli() - 1;
    let hurt = Points(left);
    crate::entities::harm_mob(&mut test.world, (place, place.1), mob, hurt, by, tick);
    assert!(bleed_mob(
        &mut test.world,
        place,
        mob,
        wound(4, 100, tick),
        by
    ));
    // The level it was on is the one above now.
    let above = (place.0, place.1 + 7);
    let population = test.world.populations.0.remove(&place).unwrap();
    test.world.populations.0.insert(above, population);
    for _ in 0..=SECOND {
        test.world.action_clock.advance(1);
        let now = test.world.action_clock.ticks();
        bleed_mobs(&mut test.world, now);
    }
    let levels = &test.world.site(place.0).levels;
    let lies = |index: u32| (levels.get(&index)).is_some_and(|l| l.corpses.contains_key(&mob));
    assert!(lies(above.1) && !lies(place.1));
}
