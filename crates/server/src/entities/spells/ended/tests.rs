//! A mob's paralysis cut short brings its turn forward.

use shared::bonus::{Effect, EndsOn, Source};
use shared::combat::HarmKind;
use shared::creature::CreatureKind;
use shared::spell::PARALYSED;

use super::super::lay_on_mob;
use super::*;
use crate::connections::tests::TestClient;
use crate::entities::Harmer;
use crate::entities::tests::beside_a_mob;

/// How long the paralysis is laid for, in ticks: longer than one Void's
/// worth, `VOID`.
const TICKS: u64 = 100;
const VOID: u64 = 60;

/// When the test's mob has its turn.
fn due(test: &TestClient, place: (SiteId, u32), mob: Id) -> u64 {
    let mut due = test.world.populations.0[&place].due.iter();
    let (tick, _) = due.find(|(_, id)| *id == mob).expect("a turn to come");
    *tick
}

/// A dwarf beside the player, just paralysed: where, which, and when.
fn paralysed() -> (TestClient, (SiteId, u32), Id, u64) {
    let mut test = beside_a_mob(CreatureKind::Dwarf, 1);
    let tick = test.world.action_clock.ticks();
    let place = *test.world.populations.0.keys().next().unwrap();
    let mob = test.world.populations.0[&place].mobs[0].id;
    let by = Harmer {
        id: test.client.entity_id(),
        position: (0, 0),
        kind: CreatureKind::Human,
        member: None,
        struck: None,
        critical: false,
        how: HarmKind::Magic,
    };
    let effect = Effect {
        source: Source::Spell(PARALYSED),
        bonuses: Vec::new(),
        start: tick,
        end: Some(tick + TICKS),
        ends_on: EndsOn::NOTHING,
    };
    assert!(lay_on_mob(&mut test.world, place, mob, effect, by, tick));
    (test, place, mob, tick)
}

#[test]
fn a_paralysis_dispelled_gives_the_mob_its_time_back() {
    let (mut test, place, mob, tick) = paralysed();
    let population = test.world.populations.0.get_mut(&place).unwrap();
    population.due.insert((tick, mob));
    population.turn_again(mob, tick);
    let held = due(&test, place, mob);
    assert!(held >= tick + TICKS, "{held} from {tick}");
    // One Void takes one count's time off it, a second all that is left.
    assert!(dispel_mob_spells(&mut test.world, place, mob, 1, tick));
    assert_eq!(due(&test, place, mob), held - VOID);
    assert!(end_mob_spells(
        &mut test.world,
        place,
        mob,
        Ends::Spells,
        tick
    ));
    assert_eq!(due(&test, place, mob), tick + 1, "as soon as can be");
}

#[test]
fn a_mob_slowed_since_gets_back_what_was_taken() {
    let (mut test, place, mob, tick) = paralysed();
    let one = find(&mut test.world, place, mob).unwrap();
    one.own_speed /= 2;
    one.repace(tick);
    end_mob_spells(&mut test.world, place, mob, Ends::Spells, tick);
    let one = find(&mut test.world, place, mob).unwrap();
    assert!(one.energy.ready(tick, one.speed));
}
