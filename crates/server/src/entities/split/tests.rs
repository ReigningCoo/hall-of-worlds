//! Oozes and slimes split when cut (Bestiary plan PR 15): into two a size
//! smaller, each with 55% of the Health left; stabs and blunt blows never
//! split one, and a Tiny one never splits.

use shared::combat::{DamageType, HarmKind, Struck};
use shared::creature::{CreatureKind, Size};
use shared::hit_location::PartKind;
use shared::id::Id;
use shared::vitals::Points;

use crate::connections::tests::TestClient;
use crate::entities::tests::beside_a_mob;
use crate::entities::{Harmer, Mob, harm_mob};

/// An ooze (or `kind`) beside the player, three cells off.
fn a_blob(kind: CreatureKind) -> TestClient {
    beside_a_mob(kind, 3)
}

/// The player harms the first mob by `harm` with a blow of `damage`.
fn hit(test: &mut TestClient, damage: DamageType, harm: Points) {
    let first = test.world.populations.0.values().next().unwrap().mobs[0].id;
    hit_one(test, first, damage, harm);
}

/// The player harms `mob` by `harm` with a blow of `damage`.
fn hit_one(test: &mut TestClient, mob: Id, damage: DamageType, harm: Points) {
    let place = *test.world.populations.0.keys().next().unwrap();
    let by = Harmer {
        id: test.client.entity_id(),
        position: test.client.visit.as_ref().unwrap().position(),
        kind: CreatureKind::Human,
        member: None,
        struck: Some(Struck {
            part: PartKind::Mass,
            side: None,
            damage,
        }),
        critical: false,
        how: HarmKind::Blow,
    };
    let tick = test.world.action_clock.ticks();
    harm_mob(&mut test.world, (place, place.1), mob, harm, by, tick);
}

/// The mobs of its kind on the level.
fn blobs(test: &TestClient, kind: CreatureKind) -> Vec<Mob> {
    let population = test.world.populations.0.values().next().unwrap();
    (population.mobs.iter())
        .filter(|mob| mob.kind == kind)
        .cloned()
        .collect()
}

fn health(test: &TestClient, mob: &Mob) -> Points {
    mob.health(test.world.action_clock.ticks())
}

#[test]
fn a_cut_splits_an_ooze_into_two_halves() {
    let mut test = a_blob(CreatureKind::Ooze);
    let before = blobs(&test, CreatureKind::Ooze).len();
    let whole = health(&test, &blobs(&test, CreatureKind::Ooze)[0]);
    let harm = Points::whole(10);
    hit(&mut test, DamageType::Cut, harm);
    let after = blobs(&test, CreatureKind::Ooze);
    assert_eq!(after.len(), before + 1, "one more ooze");
    let left = Points(whole.0 - harm.0);
    let share = shared::mob::half_health(left);
    let first = &after[0];
    let second = after.last().unwrap();
    for half in [first, second] {
        assert_eq!(half.size(), Size::Small, "a size smaller");
        assert_eq!(half.own_size(), Some(Size::Small));
        assert_eq!(health(&test, half), share, "55% of what was left");
    }
    assert_ne!(first.id, second.id);
    assert_ne!(first.position, second.position, "beside it");
    assert!(
        first.is_kept() && !second.is_kept(),
        "the new half isn't kept"
    );
}

#[test]
fn stabs_and_blunt_blows_never_split_one() {
    for damage in [DamageType::Stab, DamageType::Blunt] {
        let mut test = a_blob(CreatureKind::Slime);
        let before = blobs(&test, CreatureKind::Slime).len();
        hit(&mut test, damage, Points::whole(5));
        let after = blobs(&test, CreatureKind::Slime);
        assert_eq!(after.len(), before, "{damage:?}");
        assert_eq!(after[0].own_size(), None);
    }
}

#[test]
fn a_tiny_one_never_splits() {
    let mut test = a_blob(CreatureKind::Slime);
    hit(&mut test, DamageType::Cut, Points::whole(1));
    let halves = blobs(&test, CreatureKind::Slime).len();
    let first = &blobs(&test, CreatureKind::Slime)[0];
    assert_eq!(first.size(), Size::Tiny, "a slime's halves are Tiny");
    hit(&mut test, DamageType::Cut, Points::whole(1));
    assert_eq!(blobs(&test, CreatureKind::Slime).len(), halves);
}

/// Its site keeps the first half as the one it was; the new one, never kept,
/// leaves nothing in its save however it is harmed.
#[test]
fn a_half_that_isnt_kept_leaves_no_record() {
    let mut test = a_blob(CreatureKind::Slime);
    hit(&mut test, DamageType::Cut, Points::whole(1));
    let halves = blobs(&test, CreatureKind::Slime);
    let (first, second) = (halves[0].id, halves.last().unwrap().id);
    hit_one(&mut test, second, DamageType::Blunt, Points::whole(1));
    let (site, index) = *test.world.populations.0.keys().next().unwrap();
    let records = &test.world.site(site).levels[&index].records;
    assert!(records.contains_key(&first));
    assert!(!records.contains_key(&second));
}

/// Away from home, the new half is one more its home level waits for.
#[test]
fn a_half_split_off_away_from_home_is_counted_there() {
    let mut test = a_blob(CreatureKind::Ooze);
    let population = test.world.populations.0.values_mut().next().unwrap();
    let before = population.away;
    let mob = &mut population.mobs[0];
    mob.way_back.push(crate::entities::Hop {
        stairs: mob.position,
        to_level: mob.home_level,
        arrives: mob.position,
    });
    hit(&mut test, DamageType::Cut, Points::whole(10));
    let population = test.world.populations.0.values().next().unwrap();
    assert_eq!(population.away, before + 1);
}
