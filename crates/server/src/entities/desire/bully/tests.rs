//! A swan pecking another by the food, for show.

use shared::ability::Ability;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::spot::Spot;

use super::super::super::Doing;
use super::super::super::tests::beside_a_mob;
use super::super::Reached;
use super::{bully, pecks};
use crate::connections::tests::TestClient;

/// Two of `kind` side by side, one having just fed; a tick it would peck at.
fn feeding(kind: CreatureKind) -> (TestClient, Reached, Id, u64) {
    let mut test = beside_a_mob(kind, 4);
    let (&place, population) = test.world.populations.0.iter_mut().next().unwrap();
    let mut other = population.mobs[0].clone();
    other.id = Id::for_test(4242);
    let (x, y) = other.position;
    other.put((x, y + 1));
    population.mobs.push(other);
    let one = Reached {
        place,
        mob: population.mobs[0].id,
        at: Spot::middle_of((x, y)),
    };
    let tick = (0..100).find(|&tick| pecks(one.mob, tick)).unwrap();
    (test, one, Id::for_test(4242), tick)
}

#[test]
fn a_swan_pecks_another_by_the_food_and_harms_nobody() {
    let (mut test, one, other, tick) = feeding(CreatureKind::MuteSwan);
    let behaviours = test.world.populations.1.clone();
    test.world.acted.clear();
    bully(&mut test.world, &one, &behaviours, tick);
    let [peck] = test.world.acted[..] else {
        panic!("{:?}", test.world.acted);
    };
    assert_eq!((peck.who, peck.target), (one.mob, Some(other)));
    assert_eq!(peck.ability, Ability::Attack);
    let mobs = &test.world.populations.0[&one.place].mobs;
    let pecked = mobs.iter().find(|mob| mob.id == other).unwrap();
    assert!(matches!(pecked.doing, Doing::Shying { .. }));
    assert!(mobs.iter().all(|mob| mob.target.is_none()));
}

#[test]
fn geese_leave_each_other_be() {
    let (mut test, one, _, tick) = feeding(CreatureKind::Goose);
    let behaviours = test.world.populations.1.clone();
    test.world.acted.clear();
    bully(&mut test.world, &one, &behaviours, tick);
    assert!(test.world.acted.is_empty());
}
