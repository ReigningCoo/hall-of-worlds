//! The plains' hunts (Bestiary plan PR 8): wild dogs and hyenas after antelope,
//! lions and leopards too, wolves after elk and bison, jackals after small
//! game only; packs hunting together and herds fleeing.

use shared::creature::CreatureKind::{self, *};
use shared::facing::Heading;
use shared::id::Id;

use super::super::tests::{beside_a_mob, player, run};
use super::super::{ATTACK_GAP, Doing, Mob};
use crate::connections::tests::TestClient;

/// `hunters` from two cells east of the player facing east, one a row, and
/// a `prey` three cells further east facing them, last; no other mobs about,
/// and the player unseen (god mode).
fn hunters_and_prey(hunters: &[CreatureKind], prey: CreatureKind) -> TestClient {
    let mut test = beside_a_mob(CreatureKind::Wolf, 2);
    test.client.god_mode = true;
    let (x, y) = player(&test);
    let population = test.world.populations.0.values_mut().next().unwrap();
    let count = hunters.len() + 1;
    // Copies of the first to make over, if the level has too few.
    while population.mobs.len() < count {
        let copy = population.mobs[0].clone();
        population.mobs.push(copy);
    }
    let band = population.mobs[0].band;
    for (n, hunter) in hunters.iter().enumerate() {
        let mob = population.remake_for_test(n, *hunter, (x + 2, y + n as i64));
        mob.heading = Heading::EAST;
        mob.band = band;
    }
    population
        .remake_for_test(hunters.len(), prey, (x + 5, y))
        .heading = Heading::WEST;
    population.mobs.truncate(count);
    let kept: Vec<Id> = population.mobs.iter().map(|mob| mob.id).collect();
    population.due.retain(|(_, id)| kept.contains(id));
    test
}

fn mob(test: &TestClient, index: usize) -> Mob {
    test.world.populations.0.values().next().unwrap().mobs[index].clone()
}

fn after(hunter: &Mob, prey: &Mob) -> bool {
    match hunter.doing {
        Doing::Going { after, gap, .. } | Doing::Tracking { after, gap, .. } => {
            after == prey.id && gap == ATTACK_GAP
        }
        _ => false,
    }
}

/// Whether the hunter has gone after the prey after a tick.
fn hunts(hunter: CreatureKind, prey: CreatureKind) -> bool {
    let mut test = hunters_and_prey(&[hunter], prey);
    run(&mut test, 1);
    after(&mob(&test, 0), &mob(&test, 1))
}

#[test]
fn dogs_hyenas_and_big_cats_go_after_antelope() {
    for hunter in [WildDog, Hyena, Lion, Leopard] {
        assert!(hunts(hunter, Antelope), "{hunter:?}");
    }
}

#[test]
fn wolves_go_after_elk_and_bison_and_lions_after_bison() {
    assert!(hunts(Wolf, Elk));
    assert!(hunts(Wolf, Bison));
    assert!(hunts(Lion, Bison));
}

#[test]
fn jackals_take_only_small_game() {
    assert!(hunts(Jackal, Hare));
    assert!(!hunts(Jackal, Antelope));
    assert!(!hunts(Jackal, Bison));
}

#[test]
fn a_pack_of_wild_dogs_hunts_together() {
    let mut test = hunters_and_prey(&[WildDog, WildDog, WildDog], Antelope);
    run(&mut test, 1);
    let antelope = mob(&test, 3);
    for n in 0..3 {
        assert!(
            after(&mob(&test, n), &antelope),
            "{:?}",
            mob(&test, n).doing
        );
    }
}

#[test]
fn a_hunted_antelope_runs_from_the_hyena() {
    let mut test = hunters_and_prey(&[Hyena], Antelope);
    run(&mut test, 1);
    let (hyena, antelope) = (mob(&test, 0), mob(&test, 1));
    assert!(
        matches!(antelope.doing, Doing::Fleeing { from, .. } if from == hyena.id),
        "{:?}",
        antelope.doing
    );
}
