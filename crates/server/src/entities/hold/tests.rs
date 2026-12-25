//! A mob held takes no turn, and lands no blow, until the hold is over.

use shared::bonus::{Effect, EndsOn, Source};
use shared::combat::{Swing, Weapon};
use shared::creature::CreatureKind;
use shared::ranged::Tangle;

use super::*;
use crate::combat::{Act, Pending};
use crate::connections::tests::TestClient;
use crate::entities::entangle_mob;
use crate::entities::tests::beside_a_mob;

/// How long it is held, in ticks.
const TICKS: u64 = 40;

/// A dwarf beside the player with a turn to come now: its level, it, and the
/// tick.
fn with_a_turn() -> (TestClient, (SiteId, u32), Id, u64) {
    let mut test = beside_a_mob(CreatureKind::Dwarf, 1);
    let tick = test.world.action_clock.ticks();
    let place = *test.world.populations.0.keys().next().unwrap();
    let population = test.world.populations.0.get_mut(&place).unwrap();
    let mob = population.mobs[0].id;
    population.due.clear();
    population.due.insert((tick + 1, mob));
    (test, place, mob, tick)
}

/// When the mob's next turn is.
fn due(test: &TestClient, place: (SiteId, u32)) -> u64 {
    let due = &test.world.populations.0[&place].due;
    due.first().expect("a turn to come").0
}

#[test]
fn its_turn_comes_once_the_hold_is_over() {
    let (mut test, place, mob, tick) = with_a_turn();
    assert!(hold_mob(&mut test.world, place, mob, TICKS, tick));
    assert_eq!(test.world.populations.0[&place].due.len(), 1);
    assert!(due(&test, place) >= tick + TICKS);
}

#[test]
fn a_blow_it_was_winding_up_lands_that_much_later() {
    let (mut test, place, mob, tick) = with_a_turn();
    let swing = Swing {
        weapon: Weapon::UNARMED,
        off_hand: false,
        cost: 100,
        wind_up: 50,
    };
    let population = test.world.populations.0.get_mut(&place).unwrap();
    population.mobs[0].fight.pending = Some(Pending {
        target: Id::for_test(1),
        act: Act::Strike(swing),
        lands_at: tick + 5,
    });
    assert!(hold_mob(&mut test.world, place, mob, TICKS, tick));
    assert_eq!(due(&test, place), tick + 5 + TICKS);
}

/// A trap's hold is laid again each second it hasn't got free, after mobs
/// have had their turns: it takes none in between.
#[test]
fn entangled_it_takes_no_turn_in_the_tick_the_hold_ends() {
    let (mut test, place, mob, mut tick) = with_a_turn();
    for _ in 0..3 {
        let effect = Effect {
            source: Source::Entangled(Tangle::Snared),
            bonuses: Vec::new(),
            start: tick,
            end: Some(tick + TICKS),
            ends_on: EndsOn::NOTHING,
        };
        assert!(entangle_mob(
            &mut test.world,
            place,
            mob,
            vec![effect],
            tick
        ));
        tick += TICKS;
        assert_eq!(due(&test, place), tick + 1);
    }
}
