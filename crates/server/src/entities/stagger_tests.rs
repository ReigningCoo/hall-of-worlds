//! A bash puts a mob back (shields plan PR 7).

use shared::combat::BASH_STAGGER;
use shared::creature::CreatureKind;

use super::stagger::stagger_mob;
use super::tests::beside_a_mob;

#[test]
fn a_staggered_mob_acts_later() {
    let mut test = beside_a_mob(CreatureKind::Kobold, 1);
    let tick = test.world.action_clock.ticks();
    let place = *test.world.populations.0.keys().next().unwrap();
    let population = test.world.populations.0.get_mut(&place).unwrap();
    let id = population.mobs[0].id;
    population.due.insert((tick, id));
    let before = population.mobs[0].next_due(tick);
    assert!(stagger_mob(&mut test.world, place, id, BASH_STAGGER, tick));
    let population = &test.world.populations.0[&place];
    let mob = &population.mobs[0];
    let after = mob.next_due(tick);
    assert!(after > before, "{before} then {after}");
    assert!(population.due.contains(&(after, id)));
    assert!(!population.due.contains(&(tick, id)));
}
