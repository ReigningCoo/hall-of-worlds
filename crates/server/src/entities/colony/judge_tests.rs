use shared::behaviour::{Behaviours, Family};
use shared::creature::CreatureKind;
use shared::id::Id;

use super::super::brain::Net;
use super::Goal;
use super::inputs::Count;
use super::judge::{NUDGE, choose_goal};
use super::net::{COLONY_HIDDEN, COLONY_INPUTS, COLONY_OUTPUTS, fits};
use super::pick::{Colony, PLAN_TICKS, pick_goal};

fn colony(breed: usize) -> Colony {
    let def = Behaviours::built_in_ref().of(CreatureKind::GiantAnt);
    Colony {
        family: Family(9),
        queen_at: Some((0, 0)),
        weights: def.breeds[breed].weights,
        defence: def.breeds[breed].defence,
        alarm: None,
        trail: None,
        intruder: None,
    }
}

/// A colony net scoring every goal its own bias alone (guard, forage,
/// expand, defend, alarm).
fn biased(bias: [i32; COLONY_OUTPUTS]) -> Net {
    Net {
        hidden: vec![0; COLONY_HIDDEN * COLONY_INPUTS],
        hidden_bias: vec![0; COLONY_HIDDEN],
        out: vec![0; COLONY_OUTPUTS * COLONY_HIDDEN],
        out_bias: bias.to_vec(),
    }
}

#[test]
fn a_net_saying_nothing_picks_as_the_hand_written_goal() {
    let net = biased([0; COLONY_OUTPUTS]);
    assert!(fits(&net));
    for breed in 0..2 {
        let mut one = colony(breed);
        for plan in 0..50 {
            let tick = plan * PLAN_TICKS;
            let count = Count::default();
            let want = pick_goal(&one, tick);
            assert_eq!(choose_goal(&one, &count, (Some(&net), None), tick), want);
            assert_eq!(choose_goal(&one, &count, (None, None), tick), want);
        }
        one.alarm = Some((3, 3));
        one.intruder = Some((Id::for_test(4), (2, 2)));
        let tick = 0;
        let got = choose_goal(&one, &Count::default(), (Some(&net), None), tick);
        assert_eq!(got, pick_goal(&one, tick));
    }
}

#[test]
fn a_net_never_turns_on_anyone_outside_its_breeds_defence() {
    // However much it wants to defend, nobody within its defence: no Defend.
    let net = biased([-NUDGE, -NUDGE, -NUDGE, NUDGE, -NUDGE]);
    let goal = choose_goal(&colony(0), &Count::default(), (Some(&net), None), 0);
    assert!(!matches!(goal, Goal::Defend { .. }), "{goal:?}");
    // And with no queen the colony is broken, net or not.
    let mut broken = colony(1);
    broken.queen_at = None;
    let goal = choose_goal(&broken, &Count::default(), (Some(&net), None), 0);
    assert_eq!(goal, Goal::Broken);
}

#[test]
fn a_net_may_answer_the_alarm_before_defending_and_keeps_its_goal() {
    let mut one = colony(1);
    one.alarm = Some((3, 3));
    one.intruder = Some((Id::for_test(4), (2, 2)));
    let net = biased([0, 0, 0, -NUDGE, NUDGE]);
    let count = Count::default();
    let goal = choose_goal(&one, &count, (Some(&net), None), 0);
    assert_eq!(goal, Goal::Alarm { at: (3, 3) });
    // Nearly even, it keeps what it had.
    let even = biased([0, 0, 0, -70, 45]);
    let defend = Goal::Defend {
        against: Id::for_test(4),
        at: (2, 2),
    };
    let alarm = Goal::Alarm { at: (3, 3) };
    assert_eq!(choose_goal(&one, &count, (Some(&even), None), 0), alarm);
    assert_eq!(
        choose_goal(&one, &count, (Some(&even), Some(defend)), 0),
        defend
    );
}
