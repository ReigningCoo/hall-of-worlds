use shared::ability::Ability;

use super::*;

fn acting(lands: f32, ready: f32) -> Acting {
    Acting {
        ability: Ability::Attack,
        started: 1.0,
        lands,
        ready,
        nth: 0,
        chained: false,
    }
}

#[test]
fn it_winds_up_strikes_as_it_lands_and_eases_out_by_ready() {
    let swing = acting(1.5, 2.5);
    assert_eq!(moment(&swing, 0.5), None, "not begun");
    let early = moment(&swing, 1.05).unwrap();
    assert!(early.weight < 0.2 && early.stroke == 0.0, "{early:?}");
    let landing = moment(&swing, 1.5).unwrap();
    assert!((landing.weight - 1.0).abs() < 1e-4 && landing.stroke == 0.0);
    let struck = moment(&swing, 1.5 + STRIKE).unwrap();
    assert!((struck.stroke - 1.0).abs() < 1e-4 && struck.weight > 0.99);
    let late = moment(&swing, 2.4).unwrap();
    assert!(late.weight < 0.1 && late.stroke == 1.0, "{late:?}");
    assert_eq!(moment(&swing, 2.5), None, "over");
}

#[test]
fn a_quick_one_still_shows_its_wind_up_and_recovery() {
    let quick = acting(1.0, 1.0);
    assert!(moment(&quick, 1.05).is_some());
    assert!(moment(&quick, 1.0 + 0.12 + STRIKE + 0.2).is_some());
    assert_eq!(moment(&quick, 1.0 + 0.12 + STRIKE + 0.3), None);
}

#[test]
fn one_called_off_eases_out_without_striking() {
    let called_off = acting(2.0, 1.3);
    let after = moment(&called_off, 1.4).unwrap();
    assert_eq!(after.stroke, 0.0);
    assert_eq!(moment(&called_off, 1.6), None);
}

#[test]
fn it_is_drawn_back_after_striking() {
    let swing = acting(1.5, 2.5);
    assert_eq!(moment(&swing, 1.5 + STRIKE).unwrap().back, 0.0);
    let drawn = moment(&swing, 1.5 + STRIKE + PULL).unwrap();
    assert!((drawn.back - 1.0).abs() < 1e-4, "{drawn:?}");
}
