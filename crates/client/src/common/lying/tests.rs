use super::*;

#[test]
fn a_collapse_runs_from_standing_to_lying() {
    let lying = Lying {
        lift: 0.0,
        shift: 0.0,
        thick: 0.0,
        flat: false,
        fell: Some(10.0),
    };
    assert_eq!(lying.fallen(10.0), 0.0);
    assert!((lying.fallen(10.0 + COLLAPSE_SECONDS / 2.0) - 0.5).abs() < 1e-5);
    assert_eq!(lying.fallen(20.0), 1.0);
    let never = Lying {
        fell: None,
        ..lying
    };
    assert_eq!(never.fallen(10.0), 1.0, "a body first seen lying lies");
}

#[test]
fn vanishing_shrinks_to_nothing_then_is_gone() {
    let going = Vanishing::shrinking(5.0);
    assert_eq!(going.left(5.0), Some(1.0));
    let half = going.left(5.0 + VANISH_SECONDS / 2.0).unwrap();
    assert!((half - 0.5).abs() < 1e-5);
    assert_eq!(going.left(5.0 + VANISH_SECONDS), None);
}

#[test]
fn a_void_body_fades_for_longer() {
    let going = Vanishing::body(5.0, true);
    assert!(going.fades);
    assert!(going.left(5.0 + VANISH_SECONDS).unwrap() > 0.9);
    assert_eq!(going.left(5.0 + FADE_SECONDS), None);
    assert_eq!(Vanishing::body(5.0, false), Vanishing::shrinking(5.0));
}
