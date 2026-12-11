use super::*;

#[test]
fn a_leg_in_the_air_steps_first_and_the_others_wait_planted() {
    // Left planted behind, right in the air ahead.
    let mut settle = Settle::from(&[(-0.3, 0.0), (0.2, 0.6)]);
    settle.since = 0.05;
    assert_eq!(settle.leg(0), (-0.3, 0.0));
    let (_, lift) = settle.leg(1);
    assert!(lift > 0.0);
    // The planted one lifts only on its own turn.
    settle.since = STEP_SECONDS * 1.5;
    assert!(settle.leg(1).0.abs() < 1e-6 && settle.leg(1).1 < 1e-6);
    assert!(settle.leg(0).1 > 0.9);
}

#[test]
fn settling_ends_at_rest() {
    let mut settle = Settle::from(&[(-0.3, 0.0), (0.2, 0.6), (0.01, 0.0)]);
    assert!(!settle.done());
    settle.since = 2.0 * STEP_SECONDS;
    assert!(settle.done());
    for leg in 0..3 {
        let (sine, lift) = settle.leg(leg);
        assert!(lift < 1e-6, "leg {leg} still lifted");
        assert!(sine.abs() <= 0.01, "leg {leg} not upright");
    }
}

#[test]
fn a_planted_foot_never_moves_while_down() {
    let mut settle = Settle::from(&[(-0.3, 0.0), (0.25, 0.0)]);
    let mut last = settle.leg(0);
    for frame in 1..30 {
        settle.since = frame as f32 * 0.01;
        let now = settle.leg(0);
        if now.1 == 0.0 && last.1 == 0.0 {
            assert_eq!(now.0, last.0, "slid at {}", settle.since);
        }
        last = now;
    }
}
