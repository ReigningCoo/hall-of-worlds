use shared::dungeon::Cell;
use shared::rng::Seed;
use std::collections::BTreeSet;

use super::*;

#[test]
fn water_is_only_under_the_sky_in_open_air_places() {
    assert!(!under_sky(Cell::Water, false));
    assert!(under_sky(Cell::Water, true));
    assert!(under_sky(Cell::Ground, false));
    assert!(!under_sky(Cell::Floor, true));
}

#[test]
fn lights_come_on_over_about_an_hour() {
    let seed = Seed::new(5);
    let delays: BTreeSet<u64> = (0..100).map(|id| lights_delay(seed, (3, 4), id)).collect();
    assert!(delays.iter().all(|&delay| delay < LIGHTS_SPREAD_MINUTES));
    assert!(delays.len() > 30, "{delays:?}");
    // The same for everyone, and different in another town.
    assert_eq!(lights_delay(seed, (3, 4), 9), lights_delay(seed, (3, 4), 9));
    let elsewhere =
        (0..100).filter(|&id| lights_delay(seed, (3, 4), id) != lights_delay(seed, (9, 4), id));
    assert!(elsewhere.count() > 50);
}

#[test]
fn lightning_whites_out_the_night_and_never_darkens_the_day() {
    let night = OutsideLight {
        light: Vec3::splat(0.05),
        ..default()
    };
    assert_eq!(night.in_flash(1.0), FLASH_LIGHT);
    assert_eq!(night.in_flash(0.0), Vec3::splat(0.05));
    let day = OutsideLight {
        light: Vec3::splat(1.5),
        ..default()
    };
    assert!(day.in_flash(1.0).cmpge(Vec3::splat(1.5)).all());
}

#[test]
fn shadows_take_the_brightest_bodys_share_less_with_cloud() {
    use shared::celestial::{Body, BodyKind, BodyNow};
    let body = |light: f64| BodyNow {
        body: Body {
            kind: BodyKind::Sun,
            colour: [1.0; 3],
            colour_name: None,
            size: 1.0,
        },
        direction: [0.0, 1.0, 0.0],
        lit: 1.0,
        waxing: false,
        along: 0.0,
        light: [light, light, 0.0],
    };
    let all = [body(0.75), body(0.25)];
    let share = |cover| direct_share(&all[0], &all, cover);
    // Its part of each channel, none of a channel nothing gives.
    assert!(share(0.0).abs_diff_eq(Vec3::new(0.75, 0.75, 0.0), 0.03));
    assert!(share(0.5).abs_diff_eq(share(0.0) / 2.0, 1e-6));
    assert_eq!(share(1.0), Vec3::ZERO);
    // A faint moon's shadows are weaker than a full one's.
    let alone = |light| direct_share(&body(light), &[body(light)], 0.0).x;
    assert!(alone(0.01) < 0.5 && alone(0.2) > 0.8);
    // Nothing up gives nothing.
    let dark = [body(0.0)];
    assert_eq!(direct_share(&dark[0], &dark, 0.0), Vec3::ZERO);
}

#[test]
fn lights_in_the_wilderness_keep_their_times_as_the_player_walks() {
    let door = (81_234, 40_020);
    let from = |wilderness, site| lights_place(wilderness, site, door);
    assert_eq!(from(true, (5, 7)), from(true, (6, 7)));
    assert_eq!(from(false, (5, 7)), (5, 7));
}
