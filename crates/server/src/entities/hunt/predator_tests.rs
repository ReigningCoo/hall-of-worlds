//! Predators' hunts (Bestiary plan PR 7): lions and leopards after deer and
//! boar, tigers after boar and deer, lynx after hares, rabbits and foxes, bears
//! after deer; each leaving what it doesn't hunt.

use shared::creature::CreatureKind::{self, *};
use shared::facing::Heading;
use shared::id::Id;

use super::super::tests::{beside_a_mob, player, run};
use super::super::{ATTACK_GAP, Doing, Mob};
use crate::connections::tests::TestClient;

/// A `hunter` (mob 0) two cells east of the player facing east and a `prey`
/// (mob 1) three cells further east facing it; no other mobs about, and the
/// player unseen (god mode).
fn hunter_and_prey(hunter: CreatureKind, prey: CreatureKind) -> TestClient {
    let mut test = beside_a_mob(CreatureKind::Wolf, 2);
    test.client.god_mode = true;
    let (x, y) = player(&test);
    let population = test.world.populations.0.values_mut().next().unwrap();
    assert!(population.mobs.len() >= 2, "mobs to remake");
    population.remake_for_test(0, hunter, (x + 2, y)).heading = Heading::EAST;
    population.remake_for_test(1, prey, (x + 5, y)).heading = Heading::WEST;
    population.mobs.truncate(2);
    let kept: Vec<Id> = population.mobs.iter().map(|mob| mob.id).collect();
    population.due.retain(|(_, id)| kept.contains(id));
    test
}

fn mob(test: &TestClient, index: usize) -> Mob {
    test.world.populations.0.values().next().unwrap().mobs[index].clone()
}

/// Whether the hunter (mob 0) has gone after the prey (mob 1) after a tick.
fn hunts(hunter: CreatureKind, prey: CreatureKind) -> bool {
    let mut test = hunter_and_prey(hunter, prey);
    run(&mut test, 1);
    let (hunter, prey) = (mob(&test, 0), mob(&test, 1));
    match hunter.doing {
        Doing::Going { after, gap, .. } | Doing::Tracking { after, gap, .. } => {
            after == prey.id && gap == ATTACK_GAP
        }
        _ => false,
    }
}

#[test]
fn lions_and_leopards_go_after_deer_and_boar() {
    for hunter in [Lion, Leopard] {
        assert!(hunts(hunter, Deer), "{hunter:?}");
        assert!(hunts(hunter, Boar), "{hunter:?}");
    }
}

#[test]
fn tigers_go_after_boar_and_deer() {
    assert!(hunts(Tiger, Boar));
    assert!(hunts(Tiger, Deer));
}

#[test]
fn lynx_go_after_hares_rabbits_and_foxes() {
    for prey in [Hare, Rabbit, Fox] {
        assert!(hunts(Lynx, prey), "{prey:?}");
    }
}

#[test]
fn bears_go_after_deer() {
    assert!(hunts(Bear, Deer));
}

#[test]
fn predators_leave_what_they_dont_hunt() {
    assert!(!hunts(Lynx, Boar));
    assert!(!hunts(Tiger, Hare));
    assert!(!hunts(Bear, Hare));
}

#[test]
fn a_hunted_deer_runs_from_the_lion() {
    let mut test = hunter_and_prey(Lion, Deer);
    run(&mut test, 1);
    let (lion, deer) = (mob(&test, 0), mob(&test, 1));
    assert!(
        matches!(deer.doing, Doing::Fleeing { from, .. } if from == lion.id),
        "{:?}",
        deer.doing
    );
}
