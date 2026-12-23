use bevy::math::DVec2;
use shared::sheet::Feeling;

use super::{FIGHT_SECONDS, Fight, NEAR_FIGHT, Now, attitude, shown};
use crate::common::Attitude;

#[test]
fn ours_are_green_whatever_they_feel() {
    for feeling in [
        Feeling::None,
        Feeling::Friendly,
        Feeling::Neutral,
        Feeling::Unfriendly,
    ] {
        assert_eq!(attitude(true, feeling), Attitude::Friendly);
    }
}

#[test]
fn others_are_coloured_by_feeling_and_other_players_blue() {
    assert_eq!(attitude(false, Feeling::Unfriendly), Attitude::Unfriendly);
    assert_eq!(attitude(false, Feeling::Friendly), Attitude::Friendly);
    assert_eq!(attitude(false, Feeling::Neutral), Attitude::Neutral);
    assert_eq!(attitude(false, Feeling::None), Attitude::Neutral);
}

#[test]
fn enemies_always_have_a_bar_and_the_rest_only_with_a_reason() {
    assert!(shown(Attitude::Unfriendly, Now::default()));
    for calm in [Attitude::Friendly, Attitude::Neutral] {
        assert!(!shown(calm, Now::default()));
        let reasons = [
            Now {
                hurt: true,
                ..Now::default()
            },
            Now {
                chosen: true,
                ..Now::default()
            },
            Now {
                near_fight: true,
                ..Now::default()
            },
        ];
        assert!(reasons.into_iter().all(|now| shown(calm, now)));
    }
}

#[test]
fn near_a_fight_is_near_the_player_or_the_target() {
    let fight = Fight {
        last_attack: Some(100.0),
        player: DVec2::ZERO,
        target: Some(DVec2::new(15.0, 0.0)),
    };
    assert!(fight.near(DVec2::new(0.0, NEAR_FIGHT), 101.0));
    assert!(fight.near(DVec2::new(15.0 + NEAR_FIGHT, 0.0), 101.0));
    assert!(!fight.near(DVec2::new(0.0, NEAR_FIGHT + 0.5), 101.0));
    let alone = Fight {
        target: None,
        ..fight
    };
    assert!(!alone.near(DVec2::new(15.0, 0.0), 101.0));
}

#[test]
fn a_fight_is_over_a_while_after_the_last_attack() {
    let fight = |last_attack| Fight {
        last_attack,
        player: DVec2::ZERO,
        target: None,
    };
    let fought = fight(Some(100.0));
    assert!(fought.near(DVec2::ZERO, 100.0 + FIGHT_SECONDS - 0.1));
    assert!(!fought.near(DVec2::ZERO, 100.0 + FIGHT_SECONDS));
    assert!(!fight(None).near(DVec2::ZERO, 0.0));
}
