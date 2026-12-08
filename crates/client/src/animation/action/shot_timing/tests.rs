use shared::ability::Ability;

use super::*;

fn shot(lands: f32, ready: f32, chained: bool) -> Acting {
    Acting {
        ability: Ability::RangedAttack,
        started: 1.0,
        lands,
        ready,
        nth: 0,
        chained,
    }
}

#[test]
fn it_draws_looses_reloads_and_is_lowered_only_after() {
    let bow = shot(3.0, 6.0, false);
    assert_eq!(shot_moment(&bow, 0.5), None, "not begun");
    let drawing = shot_moment(&bow, 2.0).unwrap();
    assert_eq!(drawing.stage, Stage::Draw(0.5));
    assert!((drawing.weight - 1.0).abs() < 1e-4);
    let loosing = shot_moment(&bow, 3.1).unwrap();
    assert!(matches!(loosing.stage, Stage::Loose(share) if (share - 0.5).abs() < 1e-3));
    let reloading = shot_moment(&bow, 4.0).unwrap();
    assert!(matches!(reloading.stage, Stage::Reload(share) if share > 0.2 && share < 0.4));
    assert!((reloading.weight - 1.0).abs() < 1e-4, "still raised");
    let lowering = shot_moment(&bow, 6.2).unwrap();
    assert!(lowering.weight < 1.0 && lowering.weight > 0.0);
    assert_eq!(shot_moment(&bow, 7.0), None, "over");
}

#[test]
fn a_shot_following_straight_on_begins_raised() {
    assert!(shot_moment(&shot(3.0, 6.0, false), 1.05).unwrap().weight < 0.2);
    assert!((shot_moment(&shot(3.0, 6.0, true), 1.05).unwrap().weight - 1.0).abs() < 1e-4);
}

#[test]
fn called_off_it_is_lowered_never_loosed() {
    let off = shot(3.0, 2.0, false);
    let after = shot_moment(&off, 2.1).unwrap();
    assert_eq!(after.stage, Stage::Draw(1.0 / 2.0));
    assert!(after.weight < 1.0);
    assert_eq!(shot_moment(&off, 2.5), None);
}
