use shared::ability::Ability;
use shared::protocol::Busy;

use super::Activity;
use super::table::row;

const ALL: [Activity; 17] = [
    Activity::Chop,
    Activity::Split,
    Activity::Hammer,
    Activity::Stir,
    Activity::Knead,
    Activity::Saw,
    Activity::Sew,
    Activity::Blow,
    Activity::Scoop,
    Activity::Kindle,
    Activity::Pick,
    Activity::Butcher,
    Activity::Eat,
    Activity::Drink,
    Activity::SetDown,
    Activity::PickUp,
    Activity::Relight,
];

#[test]
fn every_row_runs_from_zero_in_order() {
    for activity in ALL {
        let row = row(activity);
        assert!(row.period > 0.0, "{activity:?}");
        assert_eq!(row.keys[0].at, 0.0, "{activity:?}");
        for pair in row.keys.windows(2) {
            assert!(pair[0].at < pair[1].at && pair[1].at < 1.0, "{activity:?}");
        }
        if let Some(strike) = row.strike {
            assert!((0.0..1.0).contains(&strike), "{activity:?}");
        }
    }
}

#[test]
fn a_loop_comes_back_round_smoothly() {
    for activity in ALL {
        let row = row(activity);
        let (start, end) = (row.at(0.0), row.at(0.9999));
        assert!(
            (start.right.pitch - end.right.pitch).abs() < 0.01,
            "{activity:?}"
        );
        assert!((start.lean - end.lean).abs() < 0.01, "{activity:?}");
        // On a key, it is that key.
        for key in row.keys {
            let at = row.at(key.at);
            assert!(
                (at.right.pitch - key.right.pitch).abs() < 1e-4,
                "{activity:?}"
            );
        }
    }
}

#[test]
fn crafts_and_gathering_are_activities_and_blows_are_not() {
    assert_eq!(
        Activity::of_ability(Ability::FellTree),
        Some(Activity::Chop)
    );
    assert_eq!(Activity::of_ability(Ability::Smith), Some(Activity::Hammer));
    assert_eq!(Activity::of_ability(Ability::Cook), Some(Activity::Stir));
    assert_eq!(Activity::of_ability(Ability::Woodwork), Some(Activity::Saw));
    assert_eq!(
        Activity::of_ability(Ability::CollectWater),
        Some(Activity::Scoop)
    );
    for ability in [
        Ability::Attack,
        Ability::RangedAttack,
        Ability::Magic,
        Ability::Defend,
    ] {
        assert_eq!(Activity::of_ability(ability), None);
    }
    assert_eq!(Activity::of_busy(Busy::Pick), Activity::Pick);
    assert_eq!(Activity::of_busy(Busy::Drink), Activity::Drink);
    assert_eq!(Activity::of_busy(Busy::PickUp), Activity::PickUp);
}

#[test]
fn the_servers_word_on_a_pick_up_already_shown_is_only_an_echo() {
    use super::Doing;
    use super::pick_up::echoed;
    let crouching = Doing {
        activity: Activity::PickUp,
        started: 10.0,
        until: 11.0,
    };
    assert!(echoed(Some(&crouching), Activity::PickUp, 10.2));
    assert!(!echoed(Some(&crouching), Activity::PickUp, 11.5));
    assert!(!echoed(Some(&crouching), Activity::Eat, 10.2));
    assert!(!echoed(None, Activity::PickUp, 10.2));
}
