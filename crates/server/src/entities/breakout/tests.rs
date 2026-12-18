//! Breaking out of a corner: the chance, the blows, the dash past.

use shared::creature::CreatureKind;
use shared::id::Id;
use shared::sheet::Feeling;
use shared::vitals::Points;
use std::collections::BTreeSet;

use super::super::cornered::tests::open_floor;
use super::super::tests::{beside_a_mob, run, the_mob};
use super::super::{Doing, Spot, cells_apart};
use super::{blows, chance, dash_to, try_breakout};
use crate::CharacterId;

#[test]
fn braver_and_more_hurt_mobs_break_out_more_often() {
    assert_eq!(chance(0, 0), 5);
    assert_eq!(chance(100, 100), 80);
    assert!(chance(60, 0) > chance(20, 0));
    assert!(chance(20, 90) > chance(20, 0));
    assert_eq!(blows(0), 2);
    assert_eq!(blows(50), 3);
    assert_eq!(blows(100), 4);
}

#[test]
fn the_dash_goes_two_cells_beyond_the_foe_or_the_nearest_free_cell_past() {
    let level = open_floor();
    let nobody = BTreeSet::new();
    assert_eq!(dash_to(&level, (0, 0), (1, 0), &nobody), Some((3, 0)));
    assert_eq!(dash_to(&level, (0, 0), (1, 1), &nobody), Some((3, 3)));
    let past = dash_to(&level, (0, 0), (1, 0), &BTreeSet::from([(3, 0)])).unwrap();
    assert!(cells_apart(past, (0, 0)) > 1, "{past:?}");
    // Its foe against the wall: still somewhere past them, never behind it.
    let past = dash_to(&level, (3, 0), (4, 0), &nobody).unwrap();
    assert!(cells_apart(past, (3, 0)) > 1, "{past:?}");
}

/// An enemy beside a mob at (5, 5), that remembers being harmed by them.
fn an_enemy_at(mob: &mut super::super::Mob, at: (i64, i64)) -> Spot {
    let character = CharacterId(Id::for_test(9));
    mob.memory
        .remember_harm(character, Points::whole(1), Feeling::Neutral);
    Spot {
        id: Id::for_test(9),
        character: Some(character),
        kind: CreatureKind::Human,
        position: at,
        at: shared::spot::Spot::middle_of(at),
        scent: 100,
        member: None,
        flight: None,
        sneaking: false,
    }
}

#[test]
fn only_a_mob_cornered_next_to_an_enemy_breaks_out() {
    let test = beside_a_mob(CreatureKind::Chicken, 4);
    let mut mob = the_mob(&test);
    mob.ways.courage = 100;
    mob.put((5, 5));
    let level = open_floor();
    let nobody = BTreeSet::new();
    let cornering = an_enemy_at(&mut mob, (4, 4));
    let broke =
        (0..100).find(|&tick| try_breakout(&mut mob.clone(), &level, &cornering, (&nobody, tick)));
    assert!(broke.is_some());
    let tick = broke.unwrap();
    assert!(try_breakout(&mut mob, &level, &cornering, (&nobody, tick)));
    assert!(matches!(
        mob.doing,
        Doing::Breakout {
            blows: 4,
            past: None,
            ..
        }
    ));
    // Out in the open, never.
    let mut free = the_mob(&test);
    free.put((0, 0));
    let enemy = an_enemy_at(&mut free, (-1, 0));
    assert!((0..100).all(|tick| !try_breakout(&mut free, &level, &enemy, (&nobody, tick))));
}

#[test]
fn breaking_out_it_strikes_its_blows_then_dashes_past_and_flees() {
    let mut test = beside_a_mob(CreatureKind::Chicken, 1);
    let me = test.client.entity_id();
    let tester = test.client.character_id.unwrap();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let mob = &mut population.mobs[0];
    mob.memory
        .remember_harm(tester, Points::whole(1), Feeling::Neutral);
    mob.doing = Doing::Breakout {
        from: me,
        blows: 3,
        past: None,
    };
    let tick = test.world.action_clock.ticks();
    population.due.insert((tick, population.mobs[0].id));
    let (mut struck, mut was_striking, mut dashed) = (0, false, false);
    for _ in 0..300 {
        run(&mut test, 1);
        let mob = the_mob(&test);
        let striking = mob.fight.pending.is_some();
        if striking && !was_striking {
            struck += 1;
        }
        was_striking = striking;
        dashed |= matches!(mob.doing, Doing::Breakout { past: Some(_), .. });
        if matches!(mob.doing, Doing::Fleeing { .. }) {
            break;
        }
    }
    assert_eq!(struck, 3);
    assert!(dashed);
    assert!(matches!(the_mob(&test).doing, Doing::Fleeing { .. }));
}
