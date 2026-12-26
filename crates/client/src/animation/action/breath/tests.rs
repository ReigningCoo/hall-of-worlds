use super::*;
use shared::breath::BreathKind;

fn breath() -> Breathing {
    Breathing {
        kind: BreathKind::Fire,
        mouth: 0,
        began: 10.0,
        due: 11.5,
        out: None,
        ended: None,
    }
}

fn long_necked() -> Body {
    Body {
        necks: vec![1],
        heads: vec![2],
        reach: 100.0,
        ..Body::default()
    }
}

/// How far the neck is turned: back is negative.
fn neck(breath: &Breathing, now: f32) -> f32 {
    let (action, weight) = breath_pose(breath, now, &long_necked(), 3);
    let (x, _, _) = action.turns[1].unwrap().to_euler(EulerRot::XYZ);
    x * weight
}

#[test]
fn the_head_goes_back_while_it_is_drawn_and_out_with_it() {
    let mut breath = breath();
    assert_eq!(neck(&breath, 10.0), 0.0);
    assert!(neck(&breath, 10.5) < -0.3, "seen well before it is out");
    assert!(neck(&breath, 11.5) < -0.7);
    breath.out = Some(11.5);
    assert!(neck(&breath, 11.9) > 0.3);
    assert!(neck(&breath, 11.5 + THRUST + HELD + LET_DOWN).abs() < 0.01);
}

#[test]
fn one_given_up_is_let_down() {
    let mut breath = breath();
    breath.ended = Some(11.0);
    assert!(neck(&breath, 11.05) < -0.3);
    assert!(neck(&breath, 11.0 + LET_DOWN).abs() < 0.01);
    assert!(breath_over(&breath, 11.5));
    assert!(!breath_over(&super::tests::breath(), 11.5));
}
