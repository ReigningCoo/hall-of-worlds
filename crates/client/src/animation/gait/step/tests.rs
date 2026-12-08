use super::*;

/// A foot on the ground goes back exactly as far as the body goes forwards: its
/// place on the ground stays put through the whole time it is down.
#[test]
fn a_planted_foot_never_slides() {
    let reach = 900.0;
    for pace in [0.5, 1.5, 3.0, 6.0] {
        let (duty, swing) = stride_shape(pace);
        let stride = stride_length(reach, pace);
        let planted = |at: f32| {
            let (sine, lift) = leg_at(at, duty, swing);
            assert_eq!(lift, 0.0);
            // The body has gone `at` of a stride; the foot is `sine` × reach ahead.
            at * stride + reach * sine
        };
        let start = planted(0.0);
        for step in 1..20 {
            let at = duty * step as f32 / 20.0;
            assert!(
                (planted(at) - start).abs() < 0.01,
                "pace {pace}: the foot slid at {at}"
            );
        }
    }
}

#[test]
fn a_leg_lifts_only_in_the_air_and_comes_back_where_it_began() {
    let (duty, swing) = stride_shape(1.5);
    let (start, _) = leg_at(0.0, duty, swing);
    let (end, lift) = leg_at(0.9999, duty, swing);
    assert!((start - end).abs() < 0.001);
    assert!(lift < 0.01);
    let (_, top) = leg_at(duty + (1.0 - duty) / 2.0, duty, swing);
    assert!((top - 1.0).abs() < 0.001);
}

#[test]
fn faster_strides_are_longer_and_feet_down_for_less_of_them() {
    let (walk_duty, walk_swing) = stride_shape(1.0);
    let (run_duty, run_swing) = stride_shape(5.0);
    assert!(run_duty < walk_duty && run_swing > walk_swing);
    assert!(stride_length(1.0, 5.0) > stride_length(1.0, 1.0));
}

#[test]
fn a_shorter_leg_swings_further_for_the_same_stride() {
    let (duty, swing) = stride_shape(1.5);
    let stride = stride_length(1000.0, 1.5);
    assert!((swing_for(stride, duty, 1000.0) - swing).abs() < 0.001);
    assert!(swing_for(stride, duty, 600.0) > swing);
}
