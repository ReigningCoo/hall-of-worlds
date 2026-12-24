//! A swan swimming on the water to get where it is going (`shared::swim::paddles`).

use shared::creature::CreatureKind;
use shared::dungeon::Cell;
use shared::protocol::ClientMessage;

use super::Doing;
use super::tests::{beside_a_mob, run};

/// One of `kind` going home over a river of deep water: whether it was ever on it.
fn crosses(kind: CreatureKind) -> bool {
    let mut test = beside_a_mob(kind, 4);
    test.send(&[ClientMessage::DevBackToStart]);
    let tick = test.world.action_clock.ticks();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let from = population.mobs[0].position;
    let river = [2, 3, 4].map(|by| from.0 + by);
    for y in from.1 - 20..=from.1 + 20 {
        for x in from.0 - 2..=from.0 + 8 {
            let cell = match river.contains(&x) {
                true => Cell::Water,
                false => Cell::Floor,
            };
            population.level.set(x, y, cell);
        }
    }
    let mob = &mut population.mobs[0];
    mob.target = None;
    mob.home = (from.0 + 6, from.1);
    mob.doing = Doing::GoingHome { since: tick };
    population.due.insert((tick, mob.id));
    (0..200).any(|_| {
        run(&mut test, 1);
        let population = test.world.populations.0.values().next().unwrap();
        river.contains(&population.mobs[0].position.0)
    })
}

#[test]
fn a_swan_swims_over_deep_water_where_a_goose_does_not() {
    assert!(crosses(CreatureKind::MuteSwan));
    assert!(!crosses(CreatureKind::Goose));
}
